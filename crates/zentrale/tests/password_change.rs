//! Ein neues Passwort sperrt auch aus, wer eine Anfrage schon vorher begonnen hat.

mod common;

use std::convert::Infallible;

use axum::body::{Body, Bytes};
use axum::http::{Request, StatusCode, header};
use common::app_without_syncthing;
use common::browser::logged_in;
use futures_util::stream;
use stellwerk_zentrale::auth::hash_password;
use stellwerk_zentrale::server::router;
use tokio::sync::oneshot;
use tower::ServiceExt;

#[tokio::test]
async fn a_token_request_begun_before_the_change_creates_none() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_without_syncthing(dir.path(), "http://127.0.0.1:9").await;
    let router = router(app.clone());
    let admin = logged_in(&router, &app).await;

    // Der Inhalt wird erst gelesen, wenn die Sitzung geprüft ist, und kommt dann erst später.
    let (waiting, session_checked) = oneshot::channel();
    let (rest, held_back) = oneshot::channel::<()>();
    let body = Body::from_stream(stream::once(async move {
        waiting.send(()).unwrap();
        held_back.await.unwrap();
        Ok::<_, Infallible>(Bytes::from(r#"{"name":"late","scope":"manage"}"#))
    }));
    let request = Request::post("/api/tokens")
        .header(header::COOKIE, admin.cookie.unwrap())
        .header("x-csrf-token", admin.csrf.unwrap())
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .unwrap();
    let answer = tokio::spawn(router.oneshot(request));
    session_checked.await.unwrap();
    let new = hash_password("another long password").unwrap();
    app.store().set_admin_password_hash(&new).await.unwrap();
    rest.send(()).unwrap();

    let status = answer.await.unwrap().unwrap().status();
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.store().api_tokens().await.unwrap(), []);
}
