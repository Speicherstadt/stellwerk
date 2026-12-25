//! Auflösen und Wiederherstellen auf dem Hub: zwei Anfragen zugleich, und der Weg zurück, wenn
//! das Aufräumen die gesicherte Fassung schon ausgedünnt hat.

mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{app_without_syncthing, start_zentrale, wait_for};
use stellwerk_engine::files::Keep;
use stellwerk_zentrale::app::App;
use stellwerk_zentrale::files::{hub_root, resolve};
use stellwerk_zentrale::store::now;
use stellwerk_zentrale::versions::{FileVersions, VersionRef, content, list, restore};

const COPY: &str = "plan.sync-conflict-20261221-103000-ABCDEFG.txt";
const TAG: &str = "20261213-214005";

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Zwei offene Fenster, derselbe Klick: Eine Anfrage gewinnt, und die Datei bleibt.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_resolves_at_once_keep_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_without_syncthing(dir.path(), "http://127.0.0.1:9").await;
    let folder = app.store().create_folder("Plan", now()).await.unwrap();
    let root = PathBuf::from(&app.hub().folders_dir).join(&folder.syncthing_folder_id);
    std::fs::create_dir_all(&root).unwrap();
    for round in 0..200 {
        std::fs::write(root.join("plan.txt"), "original").unwrap();
        std::fs::write(root.join(COPY), "copy").unwrap();
        let both = [(); 2].map(|()| {
            let (app, id) = (app.clone(), folder.id.clone());
            tokio::spawn(async move { resolve(&app, &id, COPY, Keep::Copy).await.is_ok() })
        });
        let mut resolved = 0;
        for request in both {
            resolved += usize::from(request.await.unwrap());
        }
        let left = read(&root.join("plan.txt"));
        assert_eq!((left.as_deref(), resolved), (Some("copy"), 1), "{round}");
    }
}

/// Die Version von `path` mit diesem Inhalt.
async fn version_with(app: &App, folder: &str, path: &str, text: &str) -> Option<VersionRef> {
    let files = list(app, folder).await.ok()?;
    let file = files.into_iter().find(|f| f.path == path)?;
    for version in file.versions {
        let chosen = VersionRef {
            path: path.into(),
            version_time: version.version_time,
        };
        let found = content(app, folder, &chosen).await.unwrap();
        if found.version.text.as_deref() == Some(text) {
            return Some(chosen);
        }
    }
    None
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_restores_at_once_keep_the_file() {
    let tmp = tempfile::tempdir().unwrap();
    let zentrale = start_zentrale(tmp.path()).await;
    let app = zentrale.app.clone();
    let folder = app.store().create_folder("Notizen", now()).await.unwrap();
    app.changed().await.unwrap();
    let root = hub_root(&app, &folder.id).await.unwrap();
    std::fs::create_dir_all(root.join(".stversions")).unwrap();
    for round in 0..20 {
        let path = format!("plan-{round}.md");
        std::fs::write(root.join(&path), "new").unwrap();
        let version = root.join(format!(".stversions/plan-{round}~{TAG}.md"));
        std::fs::write(version, "old").unwrap();
        let chosen = wait_for("the version", || {
            version_with(&app, &folder.id, &path, "old")
        })
        .await;
        let both = [(); 2].map(|()| {
            let (app, id, chosen) = (app.clone(), folder.id.clone(), chosen.clone());
            tokio::spawn(async move { restore(&app, &id, &[chosen]).await.is_ok() })
        });
        for request in both {
            request.await.unwrap();
        }
        assert_eq!(read(&root.join(&path)).as_deref(), Some("old"), "{round}");
    }
    zentrale.stop().await.unwrap();
}

/// Die gestaffelte Aufbewahrung löscht die Version, die Syncthing beim Wiederherstellen anlegt,
/// wenn es kurz davor schon eine gab. Zurück geht es trotzdem.
#[tokio::test]
async fn what_a_restore_replaced_can_be_restored_after_the_thinning() {
    let tmp = tempfile::tempdir().unwrap();
    let zentrale = start_zentrale(tmp.path()).await;
    let app = zentrale.app.clone();
    let folder = app.store().create_folder("Notizen", now()).await.unwrap();
    app.changed().await.unwrap();
    let root = hub_root(&app, &folder.id).await.unwrap();
    let versions = root.join(".stversions");
    std::fs::create_dir_all(&versions).unwrap();
    // `.env` legte Stellwerk bis 0.5.0 unter diesem Namen ab; Syncthing führt ihn auf, legt ihn
    // aber nicht zurück.
    for (path, version) in [
        ("plan.md", format!("plan~{TAG}.md")),
        (".env", format!(".env~{TAG}")),
    ] {
        std::fs::write(root.join(path), "newer").unwrap();
        std::fs::write(versions.join(version), "old").unwrap();
        let old = wait_for("the version", || {
            version_with(&app, &folder.id, path, "old")
        })
        .await;
        restore(&app, &folder.id, &[old]).await.unwrap();
        assert_eq!(read(&root.join(path)).as_deref(), Some("old"));

        // Syncthing überschreibt eine Version aus derselben Sekunde (lib/versioner/util.go,
        // `archiveFile`); so schnell wählt niemand.
        tokio::time::sleep(Duration::from_millis(1_100)).await;
        let listed = |files: Vec<FileVersions>| {
            let file = files.into_iter().find(|f| f.path == path).unwrap();
            file.versions.iter().filter(|v| v.size == 5).count()
        };
        let before = listed(list(&app, &folder.id).await.unwrap());
        for entry in std::fs::read_dir(&versions).unwrap().flatten() {
            let name = entry.file_name().into_string().unwrap();
            if !name.contains("stellwerk-kept") {
                std::fs::remove_file(entry.path()).unwrap();
            }
        }
        let after = listed(list(&app, &folder.id).await.unwrap());
        assert!((before, after) == (1, 1), "{before} → {after}");
        let new = version_with(&app, &folder.id, path, "newer").await.unwrap();
        restore(&app, &folder.id, &[new]).await.unwrap();
        assert_eq!(read(&root.join(path)).as_deref(), Some("newer"));
    }
    zentrale.stop().await.unwrap();
}
