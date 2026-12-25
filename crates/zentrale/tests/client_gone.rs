//! Ein Browser, der seine Anfrage abbricht: Was gespeichert ist, wird trotzdem verteilt.

mod common;

use std::time::Duration;

use common::app_without_syncthing;
use common::browser::logged_in;
use serde_json::json;
use stellwerk_zentrale::server::router;
use stellwerk_zentrale::store::now;

/// Der Server verwirft einen Handler, sobald der Client die Verbindung trennt; hier wird die
/// Anfrage dafür nach immer etwas längerer Zeit fallen gelassen.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_is_passed_on_even_if_the_browser_hangs_up() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_without_syncthing(dir.path(), "http://127.0.0.1:9").await;
    let router = router(app.clone());
    let admin = logged_in(&router, &app).await;
    let folder = app.store().create_folder("Plan", now()).await.unwrap();
    let uri = format!("/api/folders/{}", folder.id);

    for n in 0..150_u64 {
        let (router, mut admin, uri) = (router.clone(), admin.clone(), uri.clone());
        let request = tokio::spawn(async move {
            let body = json!({ "ignorePatterns": [format!("*.{n}")] });
            admin.send(&router, "PATCH", &uri, Some(body)).await
        });
        tokio::time::sleep(Duration::from_micros(100 * n)).await;
        request.abort();
        let _ = request.await;
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    let stored = app.store().revision().await.unwrap();
    assert!(stored > 10, "only {stored} changes got through");
    assert_eq!(*app.revisions().borrow(), stored);

    // Der letzte Abbruch allein sagt wenig: Jede Änderung steht auch im Verlauf.
    let logged = app.store().events(500).await.unwrap().len();
    assert_eq!(u64::try_from(logged).unwrap(), stored - 1);
}
