//! The running monitor against a stand-in for Syncthing that counts what it is asked.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};

use super::*;

#[derive(Clone, Default)]
struct Fake {
    /// Path and query of every request, in order.
    asked: Arc<Mutex<Vec<String>>>,
    /// Events not delivered yet, for the masks that name their type.
    events: Arc<Mutex<Vec<Value>>>,
}

impl Fake {
    async fn start(&self) -> Client {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let fake = self.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let fake = fake.clone();
                tokio::spawn(async move { fake.answer(socket).await });
            }
        });
        Client::new(url.parse().unwrap(), "key")
    }

    async fn answer(&self, mut socket: TcpStream) {
        let mut request = [0; 2048];
        let read = socket.read(&mut request).await.unwrap_or(0);
        let head = String::from_utf8_lossy(&request[..read]).into_owned();
        let Some(asked) = head.split(' ').nth(1) else {
            return;
        };
        self.asked.lock().unwrap().push(asked.to_string());
        let body = if asked.starts_with("/rest/events") {
            self.next_events(asked).await
        } else {
            reply(asked)
        };
        let body = body.to_string();
        let answer = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(answer.as_bytes()).await;
    }

    async fn next_events(&self, asked: &str) -> Value {
        loop {
            let found: Vec<Value> = {
                let mut events = self.events.lock().unwrap();
                let (wanted, others) = std::mem::take(&mut *events)
                    .into_iter()
                    .partition(|e| asked.contains(e["type"].as_str().unwrap()));
                *events = others;
                wanted
            };
            if !found.is_empty() {
                return found.into();
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn happens(&self, id: u64, kind: &str, data: Value) {
        let event = json!({ "id": id, "type": kind, "data": data });
        self.events.lock().unwrap().push(event);
    }

    fn count(&self, part: &str) -> usize {
        let asked = self.asked.lock().unwrap();
        asked.iter().filter(|path| path.contains(part)).count()
    }

    async fn wait_for(&self, part: &str, count: usize) {
        let reached = async {
            while self.count(part) < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(10), reached)
            .await
            .unwrap_or_else(|_| panic!("{part} asked {} times", self.count(part)));
    }
}

fn reply(asked: &str) -> Value {
    let devices = json!([{ "deviceID": "HUB" }, { "deviceID": "LAPTOP" }]);
    match asked.split('?').next().unwrap() {
        "/rest/config" => json!({
            "folders": [
                { "id": "big", "label": "", "path": "/big", "type": "sendreceive", "devices": devices },
                { "id": "small", "label": "", "path": "/small", "type": "sendreceive", "devices": devices },
            ],
            "devices": [],
        }),
        "/rest/system/status" => json!({ "myID": "HUB" }),
        "/rest/system/connections" => json!({ "connections": {} }),
        "/rest/db/status" => json!({ "state": "idle", "globalFiles": 1 }),
        "/rest/db/completion" => json!({ "completion": 100, "remoteState": "valid" }),
        _ => json!({}),
    }
}

const BIG: &str = "/rest/db/completion?folder=big";
const SMALL: &str = "/rest/db/completion?folder=small";

type Changes = mpsc::UnboundedReceiver<Vec<RemoteChange>>;

async fn watch_fake(fake: &Fake) -> (watch::Receiver<Snapshot>, Changes) {
    let client = fake.start().await;
    let (snapshots, shown) = watch::channel(Snapshot::default());
    let (changes, arrived) = mpsc::unbounded_channel();
    let options = Options { completion: true };
    tokio::spawn(run(client, options, snapshots, Some(changes)));
    fake.wait_for(SMALL, 1).await;
    fake.wait_for("/rest/events", 1).await;
    (shown, arrived)
}

#[tokio::test]
async fn an_event_of_one_folder_leaves_the_others_unread() {
    let fake = Fake::default();
    let (shown, _changes) = watch_fake(&fake).await;
    fake.happens(1, "LocalIndexUpdated", json!({ "folder": "small" }));
    fake.wait_for(SMALL, 2).await;
    fake.happens(
        2,
        "StateChanged",
        json!({ "folder": "small", "to": "idle" }),
    );
    fake.wait_for(SMALL, 3).await;

    assert_eq!(fake.count(BIG), 1);
    assert_eq!(fake.count("/rest/db/status?folder=big"), 1);
    let snapshot = shown.borrow();
    let folders: Vec<_> = snapshot.folders.iter().map(|f| f.folder.as_str()).collect();
    assert_eq!(folders, ["big", "small"]);
    assert_eq!(snapshot.completion.len(), 2);
}

#[tokio::test]
async fn an_event_without_a_folder_reads_everything() {
    let fake = Fake::default();
    let (_shown, _changes) = watch_fake(&fake).await;
    fake.happens(1, "DeviceConnected", json!({ "id": "LAPTOP" }));
    fake.wait_for(BIG, 2).await;
}

/// Syncthing keeps the last 1000 events of a mask; a burst must not wait for the snapshots.
#[tokio::test]
async fn remote_changes_arrive_without_waiting_for_a_snapshot() {
    let fake = Fake::default();
    let (_shown, mut changes) = watch_fake(&fake).await;
    let start = tokio::time::Instant::now();
    for id in 1..=5 {
        let data = json!({ "folder": "small", "path": "a", "modifiedBy": "X" });
        fake.happens(id, "RemoteChangeDetected", data);
        changes.recv().await.unwrap();
    }
    assert!(start.elapsed() < THROTTLE, "took {:?}", start.elapsed());
    assert_eq!(fake.count(SMALL), 1, "a remote change alone reads nothing");
}
