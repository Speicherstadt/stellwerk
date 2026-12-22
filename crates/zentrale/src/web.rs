//! The web UI from `web/dist`, embedded in release builds. Unknown paths outside `/api` get
//! `index.html`, so the UI's own routes work on reload. Text goes out as gzip; the API does not, so
//! that the size of an answer never tells anything about secrets in it.

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Mutex, PoisonError};

use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use flate2::Compression;
use flate2::write::GzEncoder;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../web/dist"]
#[allow_missing = true]
struct Assets;

pub async fn serve(uri: Uri, headers: HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path == "api" || path.starts_with("api/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let gzip = takes_gzip(&headers);
    match file(path, gzip).or_else(|| file("index.html", gzip)) {
        Some(response) => response,
        None => (
            StatusCode::NOT_FOUND,
            "The web UI is not built: run `bun run --filter web build`, then build the Zentrale again.",
        )
            .into_response(),
    }
}

/// Files from this size on are worth compressing.
const GZIP_FROM: usize = 1024;

fn file(path: &str, gzip: bool) -> Option<Response> {
    let path = if path.is_empty() { "index.html" } else { path };
    let asset = Assets::get(path)?;
    let mime = asset.metadata.mimetype().to_string();
    // Vite puts a content hash into every file under assets/; index.html must always be fresh.
    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let headers = [
        (header::CONTENT_TYPE, mime.clone()),
        (header::CACHE_CONTROL, cache.to_string()),
        (header::VARY, "accept-encoding".to_string()),
    ];
    if gzip && asset.data.len() >= GZIP_FROM && compressible(&mime) {
        let encoding = [(header::CONTENT_ENCODING, "gzip")];
        let body = compressed(asset.metadata.sha256_hash(), &asset.data);
        return Some((headers, encoding, body).into_response());
    }
    Some((headers, asset.data.into_owned()).into_response())
}

/// Text; images and fonts are compressed already.
fn compressible(mime: &str) -> bool {
    mime.starts_with("text/")
        || ["javascript", "json", "svg+xml"]
            .iter()
            .any(|kind| mime.ends_with(kind))
}

/// Whether the browser takes gzip: named, and not refused with a quality of zero.
fn takes_gzip(headers: &HeaderMap) -> bool {
    let accepted = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    accepted.split(',').any(|encoding| {
        let mut parts = encoding.split(';').map(str::trim);
        let named = parts.next().is_some_and(|n| n.eq_ignore_ascii_case("gzip"));
        let refused = parts
            .filter_map(|p| p.strip_prefix("q=")?.parse::<f32>().ok())
            .any(|quality| quality <= 0.0);
        named && !refused
    })
}

/// `data` as gzip, kept under its `hash`: the few files of the UI are compressed once each.
fn compressed(hash: [u8; 32], data: &[u8]) -> Bytes {
    static KEPT: Mutex<BTreeMap<[u8; 32], Bytes>> = Mutex::new(BTreeMap::new());
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let gzipped = kept.entry(hash).or_insert_with(|| {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        let written = encoder.write_all(data).and_then(|()| encoder.finish());
        written.expect("writing to memory does not fail").into()
    });
    gzipped.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepting(value: &'static str) -> HeaderMap {
        HeaderMap::from_iter([(header::ACCEPT_ENCODING, value.parse().unwrap())])
    }

    #[test]
    fn only_browsers_that_take_gzip_get_it() {
        for value in ["gzip", "br, gzip;q=0.8", "deflate,GZIP"] {
            assert!(takes_gzip(&accepting(value)), "{value}");
        }
        for value in ["", "br", "gzip;q=0", "br, gzip; q=0.0"] {
            assert!(!takes_gzip(&accepting(value)), "{value}");
        }
        assert!(!takes_gzip(&HeaderMap::new()));
    }

    #[test]
    fn text_is_compressed_and_images_are_not() {
        for mime in [
            "text/css",
            "text/javascript",
            "application/json",
            "image/svg+xml",
        ] {
            assert!(compressible(mime), "{mime}");
        }
        for mime in ["image/png", "font/woff2"] {
            assert!(!compressible(mime), "{mime}");
        }
    }

    #[test]
    fn what_is_compressed_unpacks_to_the_same() {
        let data = b"stellwerk ".repeat(500);
        let gzipped = compressed([1; 32], &data);
        assert!(gzipped.len() < data.len() / 10);
        let mut unpacked = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&*gzipped), &mut unpacked)
            .unwrap();
        assert_eq!(unpacked, data);
    }
}
