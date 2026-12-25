//! Hebt eine `.stignore` auf, die schon im Ordner lag, bevor Stellwerk ihn übernahm: Wer vorher
//! selbst Syncthing nutzte, hat darin vielleicht ausgeschlossen, was nie auf andere Geräte soll.

use std::path::{Path, PathBuf};

use crate::atomic::write_atomically;
use crate::client::Client;
use crate::error::{Result, io_at};
use crate::reconcile::ignore_lines;

/// Im Verzeichnis von Syncthing, nicht im Ordner: Dort nimmt es nur `.stignore` selbst aus
/// (lib/fs/filesystem.go, `internals`) und verteilte die Kopie.
const DIR: &str = "replaced-ignores";

/// Kopiert die Muster von `folder`, bevor `lines` sie ersetzen. `None`: Es gibt keine anderen, oder
/// sie liegen schon da.
pub(super) async fn keep(
    client: &Client,
    folder: &str,
    lines: &[String],
) -> Result<Option<PathBuf>> {
    let found = client.stored_ignores(folder).await?;
    let differ = ignore_lines(&found);
    if differ.is_empty() || differ == lines {
        return Ok(None);
    }
    let dir = client.config_dir().await?.join(DIR);
    write_once(&dir, folder, &(found.join("\n") + "\n"))
}

/// Schreibt `text` unter dem ersten freien Namen für `folder`; liegt derselbe Text schon da, nichts.
fn write_once(dir: &Path, folder: &str, text: &str) -> Result<Option<PathBuf>> {
    std::fs::create_dir_all(dir).map_err(io_at(dir))?;
    let plain = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
    let name: String = folder.chars().map(plain).collect();
    let mut number = 1;
    loop {
        let path = dir.join(format!("{name}-{number}.txt"));
        if !path.exists() {
            write_atomically(&path, text.as_bytes(), false)?;
            return Ok(Some(path));
        }
        if std::fs::read(&path).map_err(io_at(&path))? == text.as_bytes() {
            return Ok(None);
        }
        number += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_text_is_kept_once_and_none_is_replaced() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("replaced-ignores");
        let kept = |text: &str| write_once(&dir, "../a b", text).unwrap();
        assert_eq!(kept("secrets\n"), Some(dir.join("---a-b-1.txt")));
        assert_eq!(kept("secrets\n"), None);
        assert_eq!(kept("*.key\n"), Some(dir.join("---a-b-2.txt")));
        assert_eq!(kept("secrets\n"), None);
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 1);
    }
}
