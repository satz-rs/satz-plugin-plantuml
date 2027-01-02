mod host;

use host::bindings::*;

#[test]
fn describes_themed_plantuml_diagrams_without_fetching_them() {
    let (mut store, plugin) = host::load();
    let mut describe =
        |mode: &str, language: &str, source: &str, format: Option<&str>, theme: &str| {
            let block = CodeBlock {
                language: language.into(),
                source: source.into(),
                format: format.map(Into::into),
            };
            let settings: Metadata = vec![
                Node::Object(vec![
                    "mode".into(),
                    "endpoint".into(),
                    "format".into(),
                    "theme".into(),
                ]),
                Node::Text(mode.into()),
                Node::Text("https://render.test/uml/".into()),
                Node::Text("png".into()),
                Node::Text(theme.into()),
            ];
            plugin
                .call_describe_diagram(&mut store, &block, Some(&settings))
                .expect("describe-diagram should not trap")
        };

    let source = "@startuml\ntitle Olá\nAlice -> Bob\n@enduml";
    let Delivery::Requested(request) =
        describe("local", "PUML", source, None, "plain").expect("local PNG")
    else {
        panic!("expected a request for the host")
    };
    assert!(matches!(request.method, RequestMethod::Get));
    assert!(matches!(request.format, ImageFormat::Png));
    assert!(request.body.is_none() && request.content_type.is_none());
    assert_eq!(request.alt, "Olá");
    let payload = request
        .url
        .strip_prefix("https://render.test/uml/png/")
        .expect("PNG endpoint");
    assert!(!payload.is_empty());
    assert!(
        payload
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    );

    // An explicit theme overrides the setting. The same themed source must
    // yield the same payload even when the delivery mode and format change.
    let themed = "@startuml\n!theme plain\ntitle Olá\nAlice -> Bob\n@enduml";
    let Delivery::Remote(image) =
        describe("remote", "plantuml", themed, Some("svg"), "bluegray").expect("remote SVG")
    else {
        panic!("expected a browser image")
    };
    assert_eq!(image.alt, "Olá");
    assert_eq!(image.url, format!("https://render.test/uml/svg/{payload}"));

    for (language, text, format, theme, code) in [
        (
            "plantuml",
            "!include SECRET",
            None,
            "plain",
            "external_source",
        ),
        (
            "puml",
            "!theme x from SECRET",
            None,
            "plain",
            "external_source",
        ),
        ("puml", source, None, "SECRET/path", "invalid_settings"),
        ("plantuml", source, Some("pdf"), "plain", "invalid_settings"),
        ("other", source, None, "plain", "invalid_language"),
    ] {
        let problem =
            describe("local", language, text, format, theme).expect_err("refused diagram");
        assert_eq!(problem.code, code);
        assert!(!problem.message.contains("SECRET"));
    }
}
