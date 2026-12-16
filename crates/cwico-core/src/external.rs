//! Which URLs the app may hand to the browser (PRODUCT_POLICY 3.9, ADR-0030,
//! ADR-0036).
//!
//! The web view asks the user first; this is the check that still holds if
//! the web view is compromised. The allowlist is pinned here: `https` on
//! `tsumind.com` and its subdomains, port 443, nothing else.

/// The URL to open, re-serialised from the parsed value, or `None` when `raw`
/// is outside the allowlist. Callers open the returned string, never `raw`.
pub fn allowed_external_url(raw: &str) -> Option<String> {
    // Checked on the raw text: the parser would strip tabs and newlines, turn
    // `\` into `/` and decode `%74` in the host into `t`.
    if !raw.bytes().all(|b| b.is_ascii_graphic()) || raw.contains('\\') {
        return None;
    }
    let after_scheme = raw.split_once("://")?.1;
    let authority = after_scheme.split(['/', '?', '#']).next()?;
    if authority.contains('%') || authority.contains('@') {
        return None;
    }

    let url = url::Url::parse(raw).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port_or_known_default() != Some(443)
    {
        return None;
    }
    let host = url.host_str()?;
    if host.ends_with('.') || host.split('.').any(|label| label.starts_with("xn--")) {
        return None;
    }
    // Compared by label: `eviltsumind.com` and `tsumind.com.evil.vn` fail.
    if host != "tsumind.com" && !host.ends_with(".tsumind.com") {
        return None;
    }
    Some(url.as_str().to_owned())
}

#[cfg(test)]
mod tests {
    use super::allowed_external_url as allowed;

    #[test]
    fn passes_and_returns_the_reserialised_url() {
        for (raw, opened) in [
            (
                "https://tsumind.com/ung-ho?app=x",
                "https://tsumind.com/ung-ho?app=x",
            ),
            ("HTTPS://TSUMIND.COM/", "https://tsumind.com/"),
            ("https://files.tsumind.com/", "https://files.tsumind.com/"),
            ("https://tsumind.com:443/", "https://tsumind.com/"),
            ("https://tsumind.com/a%20b", "https://tsumind.com/a%20b"),
        ] {
            assert_eq!(allowed(raw).as_deref(), Some(opened), "{raw}");
        }
    }

    #[test]
    fn the_app_s_own_exits_pass() {
        for raw in [
            crate::PRODUCT_URL,
            crate::DOWNLOAD_URL,
            crate::MAKER_URL,
            crate::DONATE_URL,
        ] {
            assert!(allowed(raw).is_some(), "{raw}");
        }
    }

    #[test]
    fn refuses_everything_else() {
        for raw in [
            "http://tsumind.com/",
            "https://tsumind.com.evil.vn/",
            "https://eviltsumind.com/",
            "https://user@tsumind.com/",
            "https://@tsumind.com/",
            "https://:@tsumind.com/",
            "https://tsumind.com:8443/",
            "https://tsumind.com./",
            "https://tsumind.com\\@evil.vn/",
            "https://%74sumind.com/",
            "https://github.com/tsumind-org/tsucwico",
            "https://github.com/khac/tsucwico",
            "https://github.com/tsumind-orgx/a",
            "https://github.com/tsumind-org/../khac/x",
            "https://github.com.evil.vn/tsumind-org/",
            "https://xn--tsumnd-x.com/",
            "https://xn--a.tsumind.com/",
            "https://tsum\u{ed}nd.com/",
            "https://tsumind.com/a b",
            "https://tsumind.com/\n",
            "javascript:alert(1)",
            "intent://tsumind.com/",
            "file:///C:/Windows",
            "data:text/html,x",
            "ms-windows-store://pdp/?productid=9NABC",
            "",
        ] {
            assert_eq!(allowed(raw), None, "{raw}");
        }
    }
}
