//! The text alternative for a diagram, taken from its source.

/// In order: a comment line `alt: ...`, a `title` line where the language has
/// one, then the plain label. Any supported comment marker works.
pub(crate) fn describe(source: &str, titled: bool, label: &str) -> String {
    let comment = source.lines().find_map(|line| {
        let line = line.trim();
        let rest = ["'", "//", "%%", "#", "--", "<!--"]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))?;
        rest.trim_end_matches("-->")
            .trim_start()
            .strip_prefix("alt:")
    });
    let title = || {
        source
            .lines()
            .find_map(|line| line.trim_start().strip_prefix("title "))
    };
    let useful = |text: &str| {
        let cleaned = clean(text);
        (!cleaned.is_empty()).then_some(cleaned)
    };
    comment
        .and_then(useful)
        .or_else(|| {
            if titled {
                title().and_then(useful)
            } else {
                None
            }
        })
        .unwrap_or_else(|| label.into())
}

fn clean(text: &str) -> String {
    text.trim_matches(|c: char| c.is_whitespace() || c.is_control())
        .chars()
        .filter(|c| !c.is_control())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::plantuml("' alt: Bob greets Alice\ntitle Greeting", true, "Bob greets Alice")]
    #[case::graphviz("digraph {\n  // alt: Two steps\n}", false, "Two steps")]
    #[case::mermaid("%% alt: Two steps", false, "Two steps")]
    #[case::d2("# alt: Olá 😀", false, "Olá 😀")]
    #[case::dbml("--alt: Tables", false, "Tables")]
    #[case::bpmn("<!-- alt: Order process -->", false, "Order process")]
    #[case::title("@startuml\ntitle Greeting\nA -> B", true, "Greeting")]
    #[case::empty_comment("' alt:\ntitle Greeting", true, "Greeting")]
    #[case::title_is_a_node("title -> b", false, "X diagram")]
    #[case::block_title("title\n  long\nend title", true, "X diagram")]
    #[case::not_a_comment("alt: branch", true, "X diagram")]
    #[case::ordinary_comment("' salt: no", true, "X diagram")]
    #[case::control("' alt: a\u{0}b", true, "ab")]
    fn text_comes_from_the_author_first(
        #[case] source: &str,
        #[case] titled: bool,
        #[case] expected: &str,
    ) {
        assert_eq!(describe(source, titled, "X diagram"), expected);
    }
}
