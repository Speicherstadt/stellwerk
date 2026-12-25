//! Neue Ordner, die ein anderes Gerät mit ansieht.

use stellwerk_protocol::status::ShareState;

use super::*;

/// Der Hub sieht einen neuen Ordner erst, wenn er läuft, nie pausiert, und bekommt nur, was nicht
/// ausgeschlossen ist. Beide sind schon verbunden, wie bei einem Gerät mit einem weiteren Ordner.
#[tokio::test]
async fn the_other_side_never_sees_a_paused_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = syncthing(tmp.path().join("hub")).await;
    let device = syncthing(tmp.path().join("device")).await;
    let hub_id = hub.client().my_id().await.unwrap();
    let device_id = device.client().my_id().await.unwrap();
    let mut on_hub = desired(&tmp.path().join("copy"), Some(&device), &device_id);
    on_hub.folders[0].ignore_patterns.clear();
    applied(hub.client(), &on_hub).await;
    let on_device = desired(&games(tmp.path()), Some(&hub), &hub_id);
    let peers_only = DesiredState {
        folders: vec![],
        ..on_device.clone()
    };
    applied(device.client(), &peers_only).await;
    let all = Options { completion: true };
    until(async || snapshot(hub.client(), all).await.unwrap().connections[0].connected).await;

    interrupted_after(2, device.client(), &on_device).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    let seen = snapshot(hub.client(), all).await.unwrap();
    assert_eq!(seen.completion[0].share, ShareState::Offered);
    let own = snapshot(device.client(), all).await.unwrap();
    assert_eq!(own.folders[0].state, SyncState::Error);
    assert_eq!(own.completion, []);

    applied(device.client(), &on_device).await;
    until(async || tmp.path().join("copy/game.txt").exists()).await;
    let seen = snapshot(hub.client(), all).await.unwrap();
    assert_eq!(seen.completion[0].share, ShareState::Accepted);
    assert!(!save_was_read(hub.client()).await);
    device.stop().await.unwrap();
    hub.stop().await.unwrap();
}

/// Bricht ein Pfadwechsel nach irgendeinem Schritt ab und startet Syncthing neu, löscht das beim Hub
/// nichts, und danach kommen Dateien wieder an.
#[tokio::test]
async fn an_interrupted_move_deletes_nothing_on_the_other_side() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = syncthing(tmp.path().join("hub")).await;
    let mut device = syncthing(tmp.path().join("device")).await;
    let home = device.home().to_path_buf();
    let hub_id = hub.client().my_id().await.unwrap();
    let device_id = device.client().my_id().await.unwrap();
    let copy = games(tmp.path());
    applied(hub.client(), &desired(&copy, Some(&device), &device_id)).await;
    let mut paths = [tmp.path().join("old"), tmp.path().join("new")];
    applied(device.client(), &desired(&paths[0], Some(&hub), &hub_id)).await;
    until(async || paths[0].join("game.txt").exists()).await;

    // Löschen, anlegen, Muster setzen, starten; davor aufheben.
    for step in 1..5 {
        paths.swap(0, 1);
        let state = desired(&paths[0], Some(&hub), &hub_id);
        interrupted_after(step, device.client(), &state).await;
        device.stop().await.unwrap();
        device = syncthing(home.clone()).await;
        applied(device.client(), &state).await;
        let late = format!("late-{step}.txt");
        std::fs::write(copy.join(&late), "late").unwrap();
        hub.client().scan(FOLDER).await.unwrap();
        until(async || paths[0].join(&late).exists()).await;
        assert!(copy.join("game.txt").exists(), "deleted after step {step}");
    }
    device.stop().await.unwrap();
    hub.stop().await.unwrap();
}

async fn until(done: impl AsyncFn() -> bool) {
    let waiting = tokio::time::timeout(Duration::from_secs(60), async {
        while !done().await {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });
    waiting.await.expect("it happens within a minute");
}
