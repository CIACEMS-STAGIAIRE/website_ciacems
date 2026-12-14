//! Fetches the logo of a web site, as a browser's « new tab » page shows it:
//! the icon the page declares (`<link rel="icon">`, `apple-touch-icon`), else `/favicon.ico`.
//!
//! The server makes the request itself (no third-party favicon service learns which
//! applications the staff use). Since the address is typed by a user, the fetch is guarded:
//! only http(s), never an internal address (loopback, private network, link-local, cloud
//! metadata…), whether given literally or reached through DNS or a redirect; small timeouts;
//! capped sizes; and only real images are kept.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use reqwest::{
    Client, Url,
    dns::{Addrs, Name, Resolve, Resolving},
    redirect,
};

/// Largest logo kept (also enforced by the database).
pub const MAX_ICON: usize = 256 * 1024;
/// Only the beginning of a page is read to find its `<link>` tags.
const MAX_PAGE: usize = 512 * 1024;
const MAX_REDIRECTS: usize = 3;
const MAX_CANDIDATES: usize = 4;

/// A logo and its media type.
pub struct Icon {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
}

/// Whether an address belongs to the public internet.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public_v4(v4);
            }
            let s = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00 // unique local fc00::/7
                || (s[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
                || (s[0] == 0x2001 && s[1] == 0x0db8) // documentation
                || (s[0] == 0x0064 && s[1] == 0xff9b) // NAT64: hides an IPv4 address
                || (s[0] == 0 && s[1] == 0 && s[2] == 0 && s[3] == 0 && s[4] == 0 && s[5] == 0)) // IPv4-compatible
        }
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local() // 169.254/16: cloud metadata
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || a == 0
        || (a == 100 && (64..128).contains(&b)) // shared address space (CGNAT)
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19)) // benchmarking
        || a >= 240)
}

/// Resolves names with the system resolver, then drops every non-public address.
struct GuardedResolver;

impl Resolve for GuardedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.filter(|a| is_public(a.ip())).collect();
            if addrs.is_empty() {
                return Err("adresse interne refusée".into());
            }
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

/// The media type of an image, from its first bytes; `None` when it is not an image we keep.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() < 4 {
        return None;
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(&[0, 0, 1, 0]) {
        return Some("image/x-icon");
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let head = text.trim_start_matches('\u{feff}').trim_start();
    let lower = head.get(..head.len().min(4096))?.to_ascii_lowercase();
    if (lower.starts_with("<?xml") || lower.starts_with("<svg") || lower.starts_with("<!--")) && lower.contains("<svg") {
        return Some("image/svg+xml");
    }
    None
}

/// The attributes of an HTML tag (`rest` is what follows the tag name, up to `>`), names in lower case.
fn attributes(rest: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut it = rest.char_indices().peekable();
    let s = rest;
    loop {
        while it.peek().is_some_and(|(_, c)| c.is_whitespace() || *c == '/') {
            it.next();
        }
        let Some(&(start, _)) = it.peek() else { break };
        while it.peek().is_some_and(|(_, c)| !c.is_whitespace() && *c != '=' && *c != '/') {
            it.next();
        }
        let end = it.peek().map_or(s.len(), |(i, _)| *i);
        let name = s[start..end].to_ascii_lowercase();
        while it.peek().is_some_and(|(_, c)| c.is_whitespace()) {
            it.next();
        }
        let mut value = String::new();
        if it.peek().is_some_and(|(_, c)| *c == '=') {
            it.next();
            while it.peek().is_some_and(|(_, c)| c.is_whitespace()) {
                it.next();
            }
            match it.peek().map(|(_, c)| *c) {
                Some(q @ ('"' | '\'')) => {
                    it.next();
                    for (_, c) in it.by_ref() {
                        if c == q {
                            break;
                        }
                        value.push(c);
                    }
                }
                _ => {
                    while let Some(&(_, c)) = it.peek() {
                        if c.is_whitespace() {
                            break;
                        }
                        value.push(c);
                        it.next();
                    }
                }
            }
        }
        if name.is_empty() {
            it.next();
        } else {
            out.push((name, value));
        }
    }
    out
}

/// The icons a page declares, best first: the largest, Apple touch icons counting as 180 px.
pub fn icon_candidates(html: &str, base: &Url) -> Vec<Url> {
    let lower = html.to_ascii_lowercase();
    let mut found: Vec<(u32, usize, Url)> = Vec::new();
    let mut from = 0;
    while let Some(pos) = lower[from..].find("<link") {
        let start = from + pos + 5;
        let Some(len) = lower[start..].find('>') else { break };
        from = start + len;
        if !lower[start..].starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let attrs = attributes(&html[start..from]);
        let get = |n: &str| attrs.iter().find(|(k, _)| k == n).map(|(_, v)| v.as_str());
        let rel = get("rel").unwrap_or("").to_ascii_lowercase();
        let rels: Vec<&str> = rel.split_whitespace().collect();
        let apple = rels.iter().any(|r| r.starts_with("apple-touch-icon"));
        if !apple && !rels.contains(&"icon") {
            continue;
        }
        let Some(href) = get("href").map(|h| h.trim().replace("&amp;", "&")).filter(|h| !h.is_empty() && !h.starts_with("data:")) else {
            continue;
        };
        let Ok(url) = base.join(&href) else { continue };
        if !matches!(url.scheme(), "http" | "https") {
            continue;
        }
        let sizes = get("sizes").unwrap_or("").to_ascii_lowercase();
        let declared = sizes
            .split_whitespace()
            .map(|s| if s == "any" { 256 } else { s.split('x').next().and_then(|n| n.parse::<u32>().ok()).unwrap_or(0) })
            .max();
        let svg = get("type").is_some_and(|t| t.contains("svg")) || url.path().to_ascii_lowercase().ends_with(".svg");
        let size = match declared {
            Some(n) if n > 0 => n,
            _ if apple => 180,
            _ if svg => 256,
            _ => 16,
        };
        let order = found.len();
        found.push((size, order, url));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut out: Vec<Url> = Vec::new();
    for (_, _, u) in found {
        if !out.contains(&u) {
            out.push(u);
        }
    }
    out
}

fn client(allow_private: bool) -> Option<Client> {
    let mut b = Client::builder()
        .no_proxy()
        .redirect(redirect::Policy::none())
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(6))
        .user_agent("Mozilla/5.0 (compatible; CIACEMS-ERP/1.0; logo)");
    if !allow_private {
        b = b.dns_resolver(Arc::new(GuardedResolver));
    }
    b.build().ok()
}

/// Whether a URL may be requested: http(s), and, when the host is a literal address, a public one
/// (names are checked by the resolver).
fn allowed(url: &Url, allow_private: bool) -> bool {
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return false;
    }
    if allow_private {
        return true;
    }
    let host = url.host_str().unwrap_or("").trim_start_matches('[').trim_end_matches(']');
    match host.parse::<IpAddr>() {
        Ok(ip) => is_public(ip),
        Err(_) => true,
    }
}

/// GET with redirects followed by hand (each hop checked), reading at most `max` bytes:
/// a longer page is cut (`cut`), a longer image refused. Returns the final URL and the body.
async fn get(client: &Client, url: Url, max: usize, cut: bool, allow_private: bool) -> Option<(Url, Vec<u8>)> {
    let mut url = url;
    for _ in 0..=MAX_REDIRECTS {
        if !allowed(&url, allow_private) {
            return None;
        }
        let mut resp = client.get(url.clone()).send().await.ok()?;
        if resp.status().is_redirection() {
            let loc = resp.headers().get(reqwest::header::LOCATION)?.to_str().ok()?;
            url = url.join(loc).ok()?;
            continue;
        }
        if !resp.status().is_success() {
            return None;
        }
        if !cut && resp.content_length().is_some_and(|n| n > max as u64) {
            return None;
        }
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.ok()? {
            body.extend_from_slice(&chunk);
            if body.len() > max {
                if !cut {
                    return None;
                }
                body.truncate(max);
                break;
            }
        }
        return Some((url, body));
    }
    None
}

async fn image(client: &Client, url: Url, allow_private: bool) -> Option<Icon> {
    let (_, bytes) = get(client, url, MAX_ICON, false, allow_private).await?;
    let mime = sniff(&bytes)?;
    Some(Icon { bytes, mime })
}

/// The logo of the site at `page`, or `None` when it cannot be found or fetched.
pub async fn fetch(page: &str, allow_private: bool) -> Option<Icon> {
    let page = Url::parse(page).ok()?;
    let client = client(allow_private)?;
    let mut tried: Vec<Url> = Vec::new();
    let mut origin = page.clone();
    if let Some((final_url, html)) = get(&client, page.clone(), MAX_PAGE, true, allow_private).await {
        origin = final_url.clone();
        let html = String::from_utf8_lossy(&html);
        for url in icon_candidates(&html, &final_url).into_iter().take(MAX_CANDIDATES) {
            tried.push(url.clone());
            if let Some(icon) = image(&client, url, allow_private).await {
                return Some(icon);
            }
        }
    }
    for base in [origin, page] {
        let Ok(fav) = base.join("/favicon.ico") else { continue };
        if tried.contains(&fav) {
            continue;
        }
        tried.push(fav.clone());
        if let Some(icon) = image(&client, fav, allow_private).await {
            return Some(icon);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Url {
        Url::parse("https://app.example.com/login/index.html").unwrap()
    }

    #[test]
    fn finds_declared_icons_best_first() {
        let html = r#"<head>
            <link rel="stylesheet" href="/a.css">
            <link rel="shortcut icon" href="favicon-16.png">
            <LINK HREF='/i/192.png' Sizes="192x192" REL=icon>
            <link rel="apple-touch-icon" href="https://cdn.example.com/apple.png">
            <link rel="icon" sizes="32x32" href="/i/32.png?v=1&amp;x=2"/>
        </head>"#;
        let got: Vec<String> = icon_candidates(html, &base()).into_iter().map(|u| u.to_string()).collect();
        assert_eq!(
            got,
            [
                "https://app.example.com/i/192.png",
                "https://cdn.example.com/apple.png",
                "https://app.example.com/i/32.png?v=1&x=2",
                "https://app.example.com/login/favicon-16.png",
            ]
        );
    }

    #[test]
    fn ignores_what_is_not_an_icon() {
        let html = r#"<link rel="preload" href="/x.png"><link rel="icon" href="javascript:alert(1)">
            <link rel="icon" href="data:image/png;base64,AAAA"><linkage rel="icon" href="/no.png"><link rel="mask-icon" href="/m.svg">"#;
        assert!(icon_candidates(html, &base()).is_empty());
    }

    #[test]
    fn svg_icons_rank_as_large() {
        let html = r#"<link rel="icon" href="/f.ico"><link rel="icon" type="image/svg+xml" href="/f.svg">"#;
        let got = icon_candidates(html, &base());
        assert_eq!(got[0].path(), "/f.svg");
    }

    #[test]
    fn sniffs_images_only() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff(b"GIF89a.."), Some("image/gif"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff(&[0, 0, 1, 0, 1, 0]), Some("image/x-icon"));
        assert_eq!(sniff(b"  <?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>"), Some("image/svg+xml"));
        assert_eq!(sniff(b"<!DOCTYPE html><html><svg></svg></html>"), None);
        assert_eq!(sniff(b"<html>not found</html>"), None);
        assert_eq!(sniff(b""), None);
    }

    #[test]
    fn internal_addresses_are_not_public() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.10",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "::1",
            "::",
            "fd00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::a00:1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "41.66.1.1", "2a00:1450:4007::200e"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn literal_internal_hosts_are_refused() {
        for u in ["http://127.0.0.1:8080/", "http://[::1]/", "http://169.254.169.254/latest", "ftp://example.com/", "file:///etc/passwd"] {
            assert!(!allowed(&Url::parse(u).unwrap(), false), "{u}");
        }
        assert!(allowed(&Url::parse("https://www.e-impots.gouv.ci/").unwrap(), false));
        assert!(allowed(&Url::parse("http://127.0.0.1:8080/").unwrap(), true));
    }
}
