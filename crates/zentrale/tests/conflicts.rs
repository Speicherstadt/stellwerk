//! Konflikte auf dem Hub finden und lösen, gegen eine nachgestellte API des Hubs: welche in den
//! Verlauf kommen und was Syncthing danach einlesen soll.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{RawQuery, State};
use axum::http::StatusCode;
use axum::routing::post;
use common::receiver::{events, receiver};
use common::{app_without_syncthing, wait_for};
use stellwerk_engine::files::Keep;
use stellwerk_zentrale::app::App;
use stellwerk_zentrale::files;
use stellwerk_zentrale::model::Folder;
use stellwerk_zentrale::store::now;
use stellwerk_zentrale::webhook::{self, Settings};

const COPY: &str = "notes/plan.sync-conflict-20261221-103000-ABCDEFG.txt";

/// Nimmt `POST /rest/db/scan` an, merkt sich die Anfragen und antwortet mit `answer`.
async fn fake_hub(answer: StatusCode) -> (String, Arc<Mutex<Vec<String>>>) {
    let scans = Arc::new(Mutex::new(Vec::new()));
    let router = axum::Router::new()
        .route(
            "/rest/db/scan",
            post(
                move |State(scans): State<Arc<Mutex<Vec<String>>>>, RawQuery(query)| async move {
                    scans.lock().unwrap().push(query.unwrap_or_default());
                    answer
                },
            ),
        )
        .with_state(scans.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await });
    (format!("http://{addr}"), scans)
}

/// Ein Ordner mit `notes/plan.txt` und einer Konfliktkopie davon; dazu, wo er liegt.
async fn folder_with_conflict(app: &App) -> (Folder, PathBuf) {
    let folder = app.store().create_folder("Plan", now()).await.unwrap();
    let root = PathBuf::from(&app.hub().folders_dir).join(&folder.syncthing_folder_id);
    std::fs::create_dir_all(root.join("notes")).unwrap();
    std::fs::write(root.join("notes/plan.txt"), "original").unwrap();
    std::fs::write(root.join(COPY), "copy").unwrap();
    (folder, root)
}

/// Die Texte der Einträge einer Art, älteste zuerst.
async fn log(app: &App, kind: &str) -> Vec<String> {
    let events = app.store().events(100).await.unwrap();
    let texts = events.into_iter().filter(|e| e.kind == kind);
    texts.rev().map(|e| e.text).collect()
}

#[tokio::test]
async fn a_restart_logs_only_conflicts_that_are_not_in_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let hub = "http://127.0.0.1:9";
    let app = app_without_syncthing(dir.path(), hub).await;
    let (folder, root) = folder_with_conflict(&app).await;
    files::scan(&app).await.unwrap();
    assert_eq!(log(&app, "conflict").await, ["notes/plan.txt"]);
    // Entstanden, nachdem die Zentrale zuletzt gesucht hat.
    std::fs::write(
        root.join("late.sync-conflict-20261221-104500-ABCDEFG.txt"),
        "copy",
    )
    .unwrap();

    let app = app_without_syncthing(dir.path(), hub).await;
    let (url, received) = receiver().await;
    let _watch = webhook::enable(
        &app,
        Settings::new(&url, Duration::from_secs(3600)).unwrap(),
    )
    .unwrap();
    files::scan(&app).await.unwrap();
    files::scan(&app).await.unwrap();
    assert_eq!(log(&app, "conflict").await, ["notes/plan.txt", "late.txt"]);
    assert_eq!(app.conflicts()[&folder.id].len(), 2, "both are shown");
    let notices = wait_for("the notice of the new one", || async {
        let found = events(&received, "conflict");
        (!found.is_empty()).then_some(found)
    })
    .await;
    let texts: Vec<_> = notices.iter().map(|n| &n["text"]).collect();
    assert_eq!(texts, ["late.txt"]);
}

/// Nur was sich beim Lösen geändert hat, nicht der ganze Ordner: Der braucht bei 50.000 Dateien
/// Sekunden.
#[tokio::test]
async fn after_resolving_only_the_changed_files_are_scanned() {
    for (keep, changed) in [
        (Keep::Original, vec![COPY]),
        (Keep::Copy, vec![COPY, "notes/plan.txt"]),
        (Keep::Both, vec![COPY, "notes/plan.conflict.txt"]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (hub, scans) = fake_hub(StatusCode::OK).await;
        let app = app_without_syncthing(dir.path(), &hub).await;
        let (folder, _) = folder_with_conflict(&app).await;
        files::resolve(&app, &folder.id, COPY, keep).await.unwrap();

        let query = wait_for("the hub to be asked to scan", || async {
            scans.lock().unwrap().first().cloned()
        })
        .await;
        let subs: Vec<String> = changed
            .iter()
            .map(|path| format!("&sub={}", path.replace('/', "%2F")))
            .collect();
        let expected = format!("folder={}{}", folder.syncthing_folder_id, subs.concat());
        assert_eq!(query, expected, "{keep:?}");
        assert_eq!(scans.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn a_conflict_is_resolved_even_if_the_hub_cannot_scan() {
    let dir = tempfile::tempdir().unwrap();
    let (hub, _) = fake_hub(StatusCode::INTERNAL_SERVER_ERROR).await;
    let app = app_without_syncthing(dir.path(), &hub).await;
    let (folder, root) = folder_with_conflict(&app).await;
    files::scan(&app).await.unwrap();

    files::resolve(&app, &folder.id, COPY, Keep::Original)
        .await
        .unwrap();
    assert!(!root.join(COPY).exists());
    assert_eq!(log(&app, "resolved").await, ["original"]);
    assert!(app.conflicts().is_empty(), "the UI no longer shows it");
}
