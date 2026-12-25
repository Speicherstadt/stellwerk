//! Was der Hub dauerhaft nicht annimmt, steht im Verlauf.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::http::{Method, StatusCode};
use axum::response::IntoResponse;
use common::{app_without_syncthing, wait_for};
use serde_json::json;
use stellwerk_engine::Client;
use stellwerk_zentrale::app::App;
use stellwerk_zentrale::hub;
use stellwerk_zentrale::store::{Event, now};

async fn events(app: &App, kind: &str) -> Vec<Event> {
    let mut events = app.store().events(500).await.unwrap();
    events.retain(|event| event.kind == kind);
    events
}

/// Ein Hub, der jede Änderung ablehnt, solange `refusing` steht.
async fn refusing_hub(refusing: Arc<AtomicBool>) -> String {
    let hub = axum::Router::new().fallback(move |method: Method| {
        let refusing = refusing.clone();
        async move {
            if method != Method::GET && refusing.load(Ordering::Relaxed) {
                return (StatusCode::BAD_REQUEST, "folder path is not allowed").into_response();
            }
            axum::Json(json!({ "myID": "HUB", "version": 52, "folders": [], "devices": [] }))
                .into_response()
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, hub).await });
    format!("http://{addr}")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lasting_failure_on_the_hub_is_in_the_activity_once() {
    let tmp = tempfile::tempdir().unwrap();
    let refusing = Arc::new(AtomicBool::new(true));
    let api = refusing_hub(refusing.clone()).await;
    let app = app_without_syncthing(tmp.path(), &api).await;
    let folder = app.store().create_folder("Plan", now()).await.unwrap();
    let client = Client::new(api.parse().unwrap(), "none");
    let running = tokio::spawn(hub::run(app.clone(), client));

    let told = wait_for("the failure in the activity", || async {
        let told = events(&app, "hub_error").await;
        (!told.is_empty()).then_some(told)
    })
    .await;
    assert_eq!(told[0].folder_id.as_deref(), Some(folder.id.as_str()));
    assert_eq!(told[0].text, "folder path is not allowed");
    for _ in 0..5 {
        app.store()
            .create_folder(&format!("{}", now()), 1)
            .await
            .ok();
        app.store().touch_device("none", 1).await.unwrap();
        app.changed().await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let again = events(&app, "hub_error").await;
    let same = again.iter().filter(|e| e.folder_id == told[0].folder_id);
    assert_eq!(same.count(), 1, "{again:?}");
    running.abort();
}
