//! Ob eine Anfrage aus einer Seite derselben Herkunft kommt. Für `/mcp` und den Live-WebSocket
//! der Oberfläche: Für WebSockets gilt die Same-Origin-Policy nicht, und `SameSite=Strict` lässt
//! das Cookie auch von einer anderen Subdomain derselben Site mitgehen (RFC 6455, 10.2).

use axum::http::{HeaderMap, header};

/// A page on another host must not call the server through the browser (MCP "Security
/// Warning" under Streamable HTTP; RFC 6455, 10.2 for WebSockets). This does not stop DNS
/// rebinding, where Origin and Host agree; the bearer token or the session cookie of this host
/// does. Requests without `Origin` come from programs, not pages. Behind a proxy
/// `X-Forwarded-Host` is the own host.
pub fn same_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let host = |text: &str| {
        let authority = text.split_once("://").map_or(text, |(_, rest)| rest);
        let authority = authority.split('/').next().unwrap_or_default();
        authority
            .rsplit_once(':')
            .filter(|(_, port)| port.chars().all(|c| c.is_ascii_digit()))
            .map_or(authority, |(name, _)| name)
            .to_ascii_lowercase()
    };
    let forwarded = headers
        .get("x-forwarded-host")
        .or(headers.get(header::HOST));
    match (origin.to_str(), forwarded.and_then(|h| h.to_str().ok())) {
        (Ok(origin), Some(own)) => host(origin) == host(own),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        pairs
            .iter()
            .map(|(name, value)| {
                (
                    header::HeaderName::from_static(name),
                    HeaderValue::from_static(value),
                )
            })
            .collect()
    }

    #[test]
    fn only_pages_of_the_same_host_may_call() {
        assert!(same_origin(&headers(&[("host", "sync.example.org")])));
        assert!(same_origin(&headers(&[
            ("host", "sync.example.org:8080"),
            ("origin", "https://sync.example.org"),
        ])));
        assert!(same_origin(&headers(&[
            ("host", "127.0.0.1:8080"),
            ("x-forwarded-host", "sync.example.org"),
            ("origin", "https://sync.example.org"),
        ])));
        assert!(!same_origin(&headers(&[
            ("host", "sync.example.org"),
            ("origin", "https://evil.example"),
        ])));
        // Dieselbe Site, ein anderer Host: SameSite=Strict schickt das Cookie trotzdem mit.
        assert!(!same_origin(&headers(&[
            ("host", "sync.example.org"),
            ("origin", "https://notes.example.org"),
        ])));
        assert!(!same_origin(&headers(&[(
            "origin",
            "https://evil.example"
        )])));
    }

    /// Angriff: Wer das Netz mitliest und verändert, liefert unter http://sync.example.org eine
    /// eigene Seite aus (ohne HSTS). Sie öffnet wss://sync.example.org/api/ws; das Cookie ist
    /// `Secure` und geht trotzdem mit, wo der Browser Schemata nicht trennt (Firefox). Die Seite
    /// hat eine andere Herkunft als die Oberfläche hinter HTTPS und muss abgewiesen werden.
    #[test]
    fn angriff_eine_seite_ueber_http_ist_nicht_dieselbe_herkunft_wie_https() {
        assert!(!same_origin(&headers(&[
            ("host", "127.0.0.1:8080"),
            ("x-forwarded-host", "sync.example.org"),
            ("x-forwarded-proto", "https"),
            ("origin", "http://sync.example.org"),
        ])));
    }
}
