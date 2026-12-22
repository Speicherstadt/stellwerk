use std::path::PathBuf;

use crate::reconcile::PlanError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Syncthing answered {method} {path} with {status}: {body}")]
    Api {
        method: reqwest::Method,
        path: String,
        status: reqwest::StatusCode,
        body: String,
    },

    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("no pinned Syncthing build for {os}/{arch}")]
    UnsupportedPlatform {
        os: &'static str,
        arch: &'static str,
    },

    #[error("checksum mismatch for {asset}: expected {expected}, got {actual}")]
    Checksum {
        asset: String,
        expected: String,
        actual: String,
    },

    #[error("archive {asset} has no entry {entry}")]
    MissingEntry { asset: String, entry: String },

    #[error("archive error: {0}")]
    Archive(String),

    #[error("Syncthing did not start: {0}")]
    Startup(String),

    #[error("invalid desired state: {0}")]
    Plan(#[from] PlanError),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub(crate) fn io_at(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Error {
    let path = path.into();
    move |source| Error::Io { path, source }
}

#[cfg(test)]
mod tests {
    use crate::client::Client;
    use crate::process::free_port;

    /// Der Port der API ist bei jedem Start ein anderer; der Fehler ist derselbe.
    #[tokio::test]
    async fn a_failed_connection_does_not_name_the_port() {
        let port = free_port().unwrap();
        let client = Client::new(format!("http://127.0.0.1:{port}").parse().unwrap(), "key");
        let text = client.config().await.unwrap_err().to_string();
        assert!(text.contains("/rest/config"), "{text}");
        assert!(!text.contains(&port.to_string()), "{text}");
    }
}
