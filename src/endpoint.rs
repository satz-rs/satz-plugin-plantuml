//! Validate the configured server without disclosing it in errors.
use crate::{Problem, problem};

/// Accept HTTP(S) hosts and plain paths. The host checks the final origin.
pub(crate) fn parse(text: &str) -> Result<&str, Problem> {
    let refuse = |why: &str| problem("invalid_endpoint", format!("the endpoint {why}"));
    let Some(rest) = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
    else {
        return refuse("must start with https:// or http://");
    };
    let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    // Do not echo the address: it may hold a password.
    if authority.contains('@') {
        return refuse("must not contain a user name or password");
    }
    let port = match authority.strip_prefix('[') {
        Some(v6) => match v6.split_once(']') {
            Some((host, port)) if host.parse::<std::net::Ipv6Addr>().is_ok() => port,
            _ => return refuse("has an invalid IPv6 address"),
        },
        None => {
            let (host, port) = authority.split_at(authority.find(':').unwrap_or(authority.len()));
            if host.is_empty()
                || !host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
            {
                return refuse("has an invalid host name");
            }
            port
        }
    };
    if !port.is_empty()
        && port
            .strip_prefix(':')
            .is_none_or(|p| !p.bytes().all(|b| b.is_ascii_digit()) || p.parse::<u16>().is_err())
    {
        return refuse("has an invalid port");
    }
    let segments = path.trim_end_matches('/');
    if segments.split('/').skip(1).any(|s| {
        matches!(s, "" | "." | "..")
            || !s
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~'))
    }) {
        return refuse("path may only use plain names, with no query or fragment");
    }
    Ok(text.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("https://kroki.example.org", "https://kroki.example.org")]
    #[case("http://localhost:8000/", "http://localhost:8000")]
    #[case("http://[::1]:8000/a", "http://[::1]:8000/a")]
    #[case(
        "https://example.org/tools/plantuml/",
        "https://example.org/tools/plantuml"
    )]
    fn self_hosted_addresses_work(#[case] text: &str, #[case] expected: &str) {
        assert_eq!(parse(text).expect("valid endpoint"), expected);
    }

    #[rstest]
    #[case("")]
    #[case("kroki.example.org")]
    #[case("file:///etc/passwd")]
    #[case("javascript:alert(1)")]
    #[case("https://")]
    #[case("https:///a")]
    #[case("https://me:secret@example.org")]
    #[case("https://example.org:")]
    #[case("https://example.org:+80")]
    #[case("https://example.org:99999")]
    #[case("https://[::1")]
    #[case("https://[]")]
    #[case("https://exa mple.org")]
    #[case("https://example.org/a?token=x")]
    #[case("https://example.org?token=x")]
    #[case("https://example.org/a#b")]
    #[case("https://example.org/a/../b")]
    #[case("https://example.org/a//b")]
    #[case("https://example.org/\"onerror=")]
    fn anything_else_is_refused_without_echoing_it(#[case] text: &str) {
        let refused = parse(text).expect_err("refused");
        assert_eq!(refused.code, "invalid_endpoint");
        assert!(!refused.message.contains("secret"));
    }
}
