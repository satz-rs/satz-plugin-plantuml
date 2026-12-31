use crate::{
    alt, bounded, encode, endpoint, nonempty, plain_name, problem,
    settings::{Mode, Settings, format_name},
};
use satz_wit::bindings::diagram::{Delivery, ImageRequest, Problem, RemoteImage, RequestMethod};
use std::borrow::Cow;

pub(crate) fn describe(
    settings: Settings,
    source: &str,
    override_format: Option<&str>,
) -> Result<Delivery, Problem> {
    let endpoint = endpoint::parse(&settings.endpoint)?;
    let format = settings.format(override_format)?;
    let theme = settings.theme.as_deref();
    if theme.is_some_and(|name| !plain_name(name)) {
        return problem("invalid_settings", "`theme` must be a PlantUML theme name");
    }
    nonempty(source)?;
    check_directives(source)?;
    // Local preparation and remote display both use PlantUML's GET endpoint.
    let url = bounded(
        format!(
            "{endpoint}/{}/{}",
            format_name(format),
            encode::plantuml(&themed(source, theme))
        ),
        "split the diagram",
    )?;
    let alt = alt::describe(source, true, "PlantUML diagram");
    Ok(match settings.mode {
        Mode::Remote => Delivery::Remote(RemoteImage { url, alt }),
        Mode::Local => Delivery::Requested(ImageRequest {
            method: RequestMethod::Get,
            url,
            content_type: None,
            body: None,
            format,
            alt,
        }),
    })
}

fn check_directives(source: &str) -> Result<(), Problem> {
    if source.lines().any(|line| {
        let line = line.trim_start();
        let Some(command) = line.strip_prefix('!') else {
            return false;
        };
        let command = command.trim_start().to_ascii_lowercase();
        command.starts_with("include")
            || command.starts_with("import")
            || (command.starts_with("theme")
                && command.split_whitespace().any(|word| word == "from"))
    }) {
        return problem(
            "external_source",
            "External includes, imports and remote themes are unsupported",
        );
    }
    Ok(())
}

/// Preserve author themes. Borrow the original block unless we insert a theme.
fn themed<'s>(source: &'s str, theme: Option<&str>) -> Cow<'s, str> {
    let Some(theme) = theme else {
        return Cow::Borrowed(source);
    };
    if source
        .lines()
        .any(|line| line.trim_start().starts_with("!theme"))
    {
        return Cow::Borrowed(source);
    }
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        offset += line.len();
        if line.trim_start().starts_with("@start") {
            let (before, after) = source.split_at(offset);
            let newline = if before.ends_with('\n') { "" } else { "\n" };
            return Cow::Owned(format!("{before}{newline}!theme {theme}\n{after}"));
        }
    }
    Cow::Owned(format!("!theme {theme}\n{source}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use satz_wit::bindings::diagram::ImageFormat;
    use serde_json::{Value, json};

    fn diagram(settings: Value, source: &str) -> Result<Delivery, Problem> {
        let config =
            serde_json::from_value(settings).map_err(|_| crate::settings::invalid_settings())?;
        describe(config, source, None)
    }

    const SOURCE: &str = "@startuml\n' alt: A customer pays\ntitle Checkout\nactor Customer\nCustomer -> Shop : pagar 10 €\nShop --> Customer : receipt\n@enduml\n";

    #[rstest]
    #[case::after_start(
        "@startuml\nA -> B\n@enduml",
        "@startuml\n!theme plain\nA -> B\n@enduml"
    )]
    #[case::crlf("  @startuml x\r\nA -> B", "  @startuml x\r\n!theme plain\nA -> B")]
    #[case::no_markers("A -> B", "!theme plain\nA -> B")]
    #[case::start_only("@startuml", "@startuml\n!theme plain\n")]
    #[case::author_wins("@startuml\n!theme mars\nA -> B", "@startuml\n!theme mars\nA -> B")]
    fn a_theme_goes_inside_the_diagram(#[case] source: &str, #[case] expected: &str) {
        assert_eq!(themed(source, Some("plain")), expected);
    }

    #[test]
    fn both_modes_use_the_same_address_and_only_local_makes_a_request() {
        let settings = |mode: &str| json!({"endpoint": "https://uml.example.org/plantuml/", "mode": mode, "theme": "plain", "format": "png"});
        let remote = diagram(settings("remote"), SOURCE).expect("remote");
        let local = diagram(settings("local"), SOURCE).expect("local");
        let Delivery::Remote(RemoteImage { url, alt }) = remote else {
            panic!("expected a remote image")
        };
        assert_eq!(alt, "A customer pays");
        let payload = url
            .strip_prefix("https://uml.example.org/plantuml/png/")
            .expect("server, format, payload");
        assert_eq!(
            encode::tests::decode_plantuml(payload),
            SOURCE.replacen("@startuml\n", "@startuml\n!theme plain\n", 1)
        );
        let Delivery::Requested(request) = local else {
            panic!("expected GET")
        };
        assert_eq!(request.alt, alt);
        assert_eq!(request.url, url);
        assert_eq!(request.method, RequestMethod::Get);
        assert_eq!(request.format, ImageFormat::Png);
        assert!(request.content_type.is_none() && request.body.is_none());
    }

    #[rstest]
    #[case(json!(""))]
    #[case(json!("SECRET from http://x"))]
    #[case(json!("SECRET\n!include /etc/passwd"))]
    #[case(json!(["SECRET"]))]
    fn a_theme_cannot_smuggle_directives(#[case] theme: Value) {
        let settings = json!({"endpoint": "https://e.org", "mode": "local", "theme": theme});
        let refused = diagram(settings, "A -> B").expect_err("refused");
        assert_eq!(refused.code, "invalid_settings");
        assert!(!refused.message.contains("SECRET"));
    }

    #[rstest]
    #[case("!include secret.puml")]
    #[case(" !INCLUDEURL https://secret.example")]
    #[case("!include_once file")]
    #[case("!import /tmp/x")]
    #[case("!theme x from https://secret.example")]
    fn external_source_is_refused(#[case] source: &str) {
        let err = diagram(json!({"endpoint":"https://x.test","mode":"local"}), source)
            .expect_err("external");
        assert!(!err.message.contains("secret"));
    }
    #[test]
    fn exact_url_length_and_required_settings() {
        let config = |n: usize| json!({"endpoint":format!("https://x.test/{}","a".repeat(n)),"mode":"remote"});
        let Delivery::Remote(RemoteImage { url, .. }) = diagram(config(0), SOURCE).expect("base")
        else {
            panic!("remote")
        };
        let at = 4096 - url.len() - 1;
        for n in [at - 1, at, at + 1] {
            assert_eq!(diagram(config(n), SOURCE).is_ok(), n <= at);
        }
        for settings in [
            json!({"mode":"local"}),
            json!({"endpoint":"https://x.test"}),
        ] {
            assert!(diagram(settings, SOURCE).is_err());
        }
    }
}
