//! Wer die Konfiguration geändert hat, steht im Verlauf: im Browser oder mit welchem API-Token.

mod common;

use axum::http::StatusCode;
use common::app_without_syncthing;
use common::browser::{Browser, logged_in};
use serde_json::{Value, json};
use stellwerk_zentrale::auth::token_hash;
use stellwerk_zentrale::server::router;
use stellwerk_zentrale::store::{Scope, now};

/// (Art, Text, Token) der Einträge, der älteste zuerst.
fn entries(events: &Value) -> Vec<(&str, &str, Option<&str>)> {
    events
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .map(|event| {
            (
                event["kind"].as_str().unwrap(),
                event["text"].as_str().unwrap(),
                event["token"].as_str(),
            )
        })
        .collect()
}

#[tokio::test]
async fn every_change_is_logged_with_who_made_it() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_without_syncthing(dir.path(), "http://127.0.0.1:9").await;
    let router = router(app.clone());
    let mut admin = logged_in(&router, &app).await;
    app.store()
        .create_api_token("claude", Scope::Manage, &token_hash("stw_test"), now())
        .await
        .unwrap();
    let mut script = Browser {
        bearer: Some("stw_test".into()),
        ..Browser::default()
    };
    let phone = app
        .store()
        .add_unmanaged("PHONE", "phone", now())
        .await
        .unwrap();

    let (_, folder) = script
        .send(
            &router,
            "POST",
            "/api/folders",
            Some(json!({ "label": "Serien" })),
        )
        .await;
    let folder_uri = format!("/api/folders/{}", folder["id"].as_str().unwrap());
    let device_uri = format!("/api/devices/{}", phone.id);
    let share = |mode: Value| json!({ "changes": [{ "folderId": folder["id"], "deviceId": phone.id, "mode": mode }] });
    script
        .send(
            &router,
            "POST",
            "/api/shares",
            Some(share(json!("sendOnly"))),
        )
        .await;
    for (method, uri, body) in [
        ("POST", "/api/shares", Some(share(Value::Null))),
        (
            "PATCH",
            folder_uri.as_str(),
            Some(json!({ "label": "Filme" })),
        ),
        (
            "PATCH",
            &folder_uri,
            Some(json!({ "ignorePatterns": ["*.tmp"] })),
        ),
        ("PATCH", &device_uri, Some(json!({ "name": "pixel" }))),
        ("PATCH", &device_uri, Some(json!({ "approved": false }))),
        ("DELETE", &folder_uri, None),
        ("DELETE", &device_uri, None),
    ] {
        let (status, answer) = admin.send(&router, method, uri, body).await;
        assert!(status.is_success(), "{method} {uri}: {answer}");
    }

    let (status, events) = admin.send(&router, "GET", "/api/events", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        entries(&events),
        [
            ("folder_created", "", Some("claude")),
            ("share", "sendOnly", Some("claude")),
            ("share", "off", None),
            ("folder_renamed", "Serien", None),
            ("folder_ignore", "", None),
            ("device_renamed", "phone", None),
            ("device_blocked", "", None),
            ("folder_removed", "Filme", None),
            ("device_removed", "pixel", None),
        ]
    );
}

#[tokio::test]
async fn a_refused_change_is_not_logged() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_without_syncthing(dir.path(), "http://127.0.0.1:9").await;
    let router = router(app.clone());
    let mut admin = logged_in(&router, &app).await;
    let change = json!({ "changes": [{ "folderId": "no", "deviceId": "no", "mode": "sendOnly" }] });
    let (status, _) = admin
        .send(&router, "POST", "/api/shares", Some(change))
        .await;
    assert!(status.is_client_error());
    let (_, events) = admin.send(&router, "GET", "/api/events", None).await;
    assert_eq!(entries(&events), []);
}
