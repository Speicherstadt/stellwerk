//! Revert gibt eigene Änderungen auf; vorher muss jede davon eine Kopie in `.stversions` haben.
//! Gegen ein nachgebautes Syncthing, das nur `/rest/db/localchanged` (seitenweise, wie
//! lib/model/model.go, `LocalChangedFolderFiles`) und `/rest/db/revert` beantwortet: So lassen
//! sich mehr als eine Seite eigener Änderungen und ein Fehler beim Sichern ohne echtes Syncthing
//! mit 65 537 Dateien nachstellen.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use serde_json::{Value, json};
use stellwerk_engine::Client;
use stellwerk_engine::files::utc;
use stellwerk_engine::out_of_sync::revert;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const FOLDER: &str = "paw-patrol-world";

/// Liest `name=wert` aus der Abfrage einer URL.
fn query_value(target: &str, name: &str) -> Option<usize> {
    let (_, query) = target.split_once('?')?;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(&format!("{name}=")))
        .and_then(|value| value.parse().ok())
}

/// Eine eigene Änderung, wie Syncthing sie meldet (lib/api/api.go, `fileIntfJSONMap`).
fn item(name: &str, kind: &str, deleted: bool) -> Value {
    let kind = format!("FILE_INFO_TYPE_{kind}");
    json!({ "name": name, "type": kind, "deleted": deleted, "localFlags": 8 })
}

/// Ein Syncthing, das bei der n-ten Frage (ab 0) `report(n)` als eigene Änderungen meldet;
/// `reverted` wird wahr, sobald jemand `POST /rest/db/revert` schickt.
async fn fake_syncthing(
    report: impl Fn(usize) -> Vec<Value> + Send + Sync + 'static,
    reverted: Arc<AtomicBool>,
) -> Client {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", listener.local_addr().unwrap());
    let report = Arc::new(report);
    let asked = Arc::new(AtomicUsize::new(0));
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let (report, asked, reverted) = (report.clone(), asked.clone(), reverted.clone());
            tokio::spawn(async move {
                let mut request = Vec::new();
                let mut buf = [0u8; 4096];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = socket.read(&mut buf).await.unwrap();
                    if n == 0 {
                        return;
                    }
                    request.extend_from_slice(&buf[..n]);
                }
                let text = String::from_utf8_lossy(&request);
                let mut line = text.lines().next().unwrap_or_default().split(' ');
                let (method, target) = (line.next().unwrap_or_default(), line.next().unwrap());
                let body = if target.starts_with("/rest/db/localchanged") {
                    let page = query_value(target, "page").unwrap_or(1);
                    let per_page = query_value(target, "perpage").unwrap_or(1 << 16);
                    if page == 1 {
                        asked.fetch_add(1, Ordering::SeqCst);
                    }
                    let files: Vec<_> = report(asked.load(Ordering::SeqCst) - 1)
                        .into_iter()
                        .skip((page - 1) * per_page)
                        .take(per_page)
                        .collect();
                    json!({ "files": files, "page": page, "perpage": per_page }).to_string()
                } else if method == "POST" && target.starts_with("/rest/db/revert") {
                    reverted.store(true, Ordering::SeqCst);
                    String::new()
                } else {
                    String::from("{}")
                };
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(reply.as_bytes()).await.unwrap();
                socket.shutdown().await.ok();
            });
        }
    });
    Client::new(base.parse().unwrap(), "key")
}

fn write(root: &Path, path: &str, contents: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, contents).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn revert_puts_aside_local_changes_beyond_the_first_page() {
    let dir = tempfile::tempdir().unwrap();
    // Eine volle Seite eigener Änderungen (Syncthings Standard ohne `perpage`: 65 536), die es
    // auf der Platte nicht mehr gibt, und danach eine Datei, die nur dieses Gerät hat: Revert
    // löscht sie (lib/model/folder_recvonly.go, `revert`), also braucht sie eine Kopie.
    let mut changed: Vec<Value> = (0..1 << 16)
        .map(|i| item(&format!("gone/{i}.txt"), "FILE", true))
        .collect();
    changed.push(item("Saved/Late.sav", "FILE", false));
    write(dir.path(), "Saved/Late.sav", "nur hier gespeichert");
    let reverted = Arc::new(AtomicBool::new(false));
    let client = fake_syncthing(move |_| changed.clone(), reverted.clone()).await;

    let result = revert(&client, FOLDER, dir.path(), 0, utc).await.unwrap();

    assert!(reverted.load(Ordering::SeqCst));
    assert_eq!(
        result.backups,
        [".stversions/Saved/Late~19700101-000000.sav"]
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join(&result.backups[0])).unwrap(),
        "nur hier gespeichert"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_copy_that_fails_stops_the_revert() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "Saved/Game.sav", "auf dem Deck gespeichert");
    // `.stversions` ist hier eine Datei: Die Kopie lässt sich nicht ablegen, wie bei voller
    // Platte oder fehlenden Rechten.
    write(dir.path(), ".stversions", "keine Ablage");
    let reverted = Arc::new(AtomicBool::new(false));
    let client = fake_syncthing(
        |_| vec![item("Saved/Game.sav", "FILE", false)],
        reverted.clone(),
    )
    .await;

    let result = revert(&client, FOLDER, dir.path(), 0, utc).await;

    assert!(result.is_err(), "{result:?}");
    assert!(!reverted.load(Ordering::SeqCst), "reverted without a copy");
    assert_eq!(
        std::fs::read_to_string(dir.path().join("Saved/Game.sav")).unwrap(),
        "auf dem Deck gespeichert"
    );
}

/// Syncthing meldet eine Datei, die hier nicht zu finden ist: Dann stimmt der Ort nicht oder die
/// Liste ist alt, und eine Änderung ginge ohne Kopie verloren.
#[tokio::test(flavor = "multi_thread")]
async fn a_reported_file_that_is_not_found_stops_the_revert() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "Saved/Game.sav", "auf dem Deck gespeichert");
    let reverted = Arc::new(AtomicBool::new(false));
    let list = |_| {
        vec![
            item("Saved/Game.sav", "FILE", false),
            item("Saved/Other.sav", "FILE", false),
        ]
    };
    let client = fake_syncthing(list, reverted.clone()).await;

    let error = revert(&client, FOLDER, dir.path(), 0, utc)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Saved/Other.sav"), "{error}");

    let elsewhere = Path::new("~/Stellwerk/F");
    let result = revert(&client, FOLDER, elsewhere, 0, utc).await;
    assert!(result.is_err(), "{result:?}");
    assert!(!reverted.load(Ordering::SeqCst), "reverted without a copy");
}

/// Kurz vor dem Zurücksetzen gelöscht: Syncthing liest die Datei neu ein und meldet sie danach
/// als gelöscht; zu sichern ist dann nichts mehr.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_deleted_just_now_does_not_stop_the_revert() {
    let dir = tempfile::tempdir().unwrap();
    let reverted = Arc::new(AtomicBool::new(false));
    let list = |asked| vec![item("Saved/Game.sav", "FILE", asked > 0)];
    let client = fake_syncthing(list, reverted.clone()).await;
    let result = revert(&client, FOLDER, dir.path(), 0, utc).await.unwrap();
    assert!(result.backups.is_empty(), "{result:?}");
    assert!(reverted.load(Ordering::SeqCst));
}

/// Während gesichert wird, liest Syncthing eine weitere Änderung ein; Revert nähme auch sie mit.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_read_in_while_copying_gets_a_copy_too() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a.sav", "a");
    write(dir.path(), "b.sav", "b");
    let reverted = Arc::new(AtomicBool::new(false));
    let list = |asked| {
        let names = ["a.sav", "b.sav"].into_iter().take(asked + 1);
        names.map(|name| item(name, "FILE", false)).collect()
    };
    let client = fake_syncthing(list, reverted.clone()).await;
    let result = revert(&client, FOLDER, dir.path(), 0, utc).await.unwrap();
    assert_eq!(
        result.backups,
        [
            ".stversions/a~19700101-000000.sav",
            ".stversions/b~19700101-000000.sav"
        ]
    );
    assert!(reverted.load(Ordering::SeqCst));
}

// Unter Windows überträgt Syncthing keine Links.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn directories_need_no_copy_and_links_are_kept_as_links() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "new/a.sav", "a");
    std::os::unix::fs::symlink("nowhere", dir.path().join("link")).unwrap();
    let reverted = Arc::new(AtomicBool::new(false));
    let list = |_| {
        vec![
            item("new", "DIRECTORY", false),
            item("new/a.sav", "FILE", false),
            item("link", "SYMLINK", false),
        ]
    };
    let client = fake_syncthing(list, reverted.clone()).await;
    let result = revert(&client, FOLDER, dir.path(), 0, utc).await.unwrap();
    assert_eq!(
        result.backups,
        [
            ".stversions/new/a~19700101-000000.sav",
            ".stversions/link~19700101-000000"
        ]
    );
    let kept = std::fs::read_link(dir.path().join(&result.backups[1])).unwrap();
    assert_eq!(kept, Path::new("nowhere"));
    assert!(reverted.load(Ordering::SeqCst));
}
