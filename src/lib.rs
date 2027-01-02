//! Describe PlantUML images. Only the host can send a request.
//! GET URLs encode the entire source, so errors must never echo URLs or input.
mod alt;
mod encode;
mod endpoint;
mod languages;
mod request;
mod settings;

use satz_wit::bindings::diagram::*;

satz_wit::embed_manifest!();

struct PlantUml;

impl Guest for PlantUml {
    fn describe_diagram(block: CodeBlock, settings: Option<Metadata>) -> Result<Delivery, Problem> {
        let settings: settings::Settings =
            satz_wit::diagram::deserialize(settings.ok_or_else(settings::invalid_settings)?)
                .map_err(|_| settings::invalid_settings())?;
        if !languages::LANGUAGES
            .iter()
            .any(|name| name.eq_ignore_ascii_case(&block.language))
        {
            return problem("invalid_language", "Use plantuml or puml");
        }
        request::describe(settings, &block.source, block.format.as_deref())
    }
}
// Check the typed entry point on native builds too.
const _: fn(CodeBlock, Option<Metadata>) -> Result<Delivery, Problem> = PlantUml::describe_diagram;
satz_wit::export_capabilities!(@typed PlantUml);

fn problem<T>(code: &'static str, message: impl Into<String>) -> Result<T, Problem> {
    Err(Problem {
        code: code.into(),
        message: message.into(),
    })
}

/// Keep the request line within the supported server limit.
const MAX_URL: usize = 4096;

fn bounded(url: String, advice: &str) -> Result<String, Problem> {
    if url.len() > MAX_URL {
        return problem(
            "diagram_url_too_long",
            format!(
                "this diagram needs a {} byte URL and servers commonly stop at {MAX_URL}; {advice}",
                url.len()
            ),
        );
    }
    Ok(url)
}

fn nonempty(source: &str) -> Result<(), Problem> {
    if source.trim().is_empty() {
        return problem("empty_diagram", "the diagram has no source");
    }
    Ok(())
}

fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(mode: &str, lang: &str, format: Option<&str>) -> Result<Delivery, Problem> {
        let settings = vec![
            Node::Object(vec!["mode".into(), "endpoint".into()]),
            Node::Text(mode.into()),
            Node::Text("https://x.test/uml".into()),
        ];
        PlantUml::describe_diagram(
            CodeBlock {
                source: "' alt: Hello\nBob -> Bob".into(),
                language: lang.into(),
                format: format.map(Into::into),
            },
            Some(settings),
        )
    }
    #[test]
    fn delivery_modes() {
        let Delivery::Requested(req) = run("local", "puml", Some("png")).expect("png") else {
            panic!("request")
        };
        assert!(matches!(req.method, RequestMethod::Get));
        assert!(matches!(req.format, ImageFormat::Png));
        assert!(req.url.starts_with("https://x.test/uml/png/"));
        assert_eq!(req.alt, "Hello");
        assert!(req.body.is_none() && req.content_type.is_none());
        let Delivery::Remote(remote) = run("remote", "plantuml", None).expect("svg") else {
            panic!("remote")
        };
        assert!(remote.url.starts_with("https://x.test/uml/svg/"));
    }
    #[test]
    fn failures_are_typed_and_redacted() {
        let failure = run("SECRET", "plantuml", None).expect_err("mode");
        assert_eq!(failure.code, "invalid_settings");
        assert!(!failure.message.contains("SECRET"));
        assert!(run("remote", "other", None).is_err());
        assert!(run("local", "plantuml", Some("pdf")).is_err());
    }

    #[test]
    fn block_format_overrides_the_configured_format() {
        let config = vec![
            Node::Object(vec!["mode".into(), "endpoint".into(), "format".into()]),
            Node::Text("remote".into()),
            Node::Text("https://x.test".into()),
            Node::Text("svg".into()),
        ];
        let block = CodeBlock {
            language: "PUML".into(),
            source: "Alice -> Bob".into(),
            format: Some("png".into()),
        };
        let Delivery::Remote(image) = PlantUml::describe_diagram(block, Some(config)).expect("png")
        else {
            panic!("remote")
        };
        assert!(image.url.starts_with("https://x.test/png/"));
    }
}
