use super::*;

fn waits_after_failures(count: usize) -> Vec<u64> {
    let mut pause = MIN_PAUSE;
    (0..count)
        .map(|_| {
            let (wait, next) = backoff(None, pause);
            pause = next;
            wait.as_secs()
        })
        .collect()
}

#[test]
fn failures_wait_one_second_then_double_up_to_thirty() {
    assert_eq!(waits_after_failures(7), [1, 2, 4, 8, 16, 30, 30]);
}

#[test]
fn the_link_after_a_session_says_why_it_ended() {
    let rejected = End::Rejected("unknown device".into());
    assert_eq!(
        link_after(Some(&rejected)),
        Link::Rejected {
            reason: "unknown device".into()
        }
    );
    assert_eq!(link_after(Some(&End::Closed)), Link::Offline);
    assert_eq!(link_after(None), Link::Offline);
}

/// Eine Abweisung erreicht das Tray-Icon, mit ihrem Grund, während der Agent eine Minute
/// wartet.
#[tokio::test]
async fn a_rejection_reaches_the_tray_while_the_agent_waits() {
    use futures_util::SinkExt;
    use stellwerk_protocol::messages::ServerMessage;
    use tokio_tungstenite::tungstenite::Message;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let mut socket = tokio_tungstenite::accept_async(tcp).await.unwrap();
            let rejected = ServerMessage::Rejected {
                reason: "this device is blocked".into(),
            };
            let text = serde_json::to_string(&rejected).unwrap();
            socket.send(Message::text(text)).await.unwrap();
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let mut config = AgentConfig {
        server,
        secret_key: crate::identity::new_secret(),
        enrollment_code: None,
        ca: None,
    };
    let client = Client::new("http://127.0.0.1:9".parse().unwrap(), "unused");
    let report = Report {
        name: "laptop".into(),
        os: "linux".into(),
        syncthing_id: "AAAA".into(),
        syncthing_version: "v2".into(),
    };
    let feed = Feed::default();
    let mut shown = feed.subscribe();
    let (_snapshots, mut status) = watch::channel(Snapshot::default());
    let session = Session {
        data_dir: dir.path(),
        client: &client,
        report: &report,
        feed: &feed,
    };
    let rejected = Link::Rejected {
        reason: "this device is blocked".into(),
    };
    tokio::select! {
        () = follow_zentrale(session, &mut config, &mut status) => panic!("ended without an update"),
        seen = shown.wait_for(|status| status.link == rejected) => assert!(seen.is_ok()),
        () = tokio::time::sleep(Duration::from_secs(10)) => panic!("the tray never heard of the rejection"),
    }
}

#[test]
fn only_zero_turns_the_tray_off() {
    assert!(tray_wanted(None));
    assert!(tray_wanted(Some("1")));
    assert!(!tray_wanted(Some("0")));
}

#[test]
fn a_rejection_or_a_closed_session_starts_over() {
    let rejected = End::Rejected("no".into());
    assert_eq!(
        backoff(Some(&rejected), MAX_PAUSE),
        (REJECTED_PAUSE, MIN_PAUSE)
    );
    assert_eq!(
        backoff(Some(&End::Closed), MAX_PAUSE),
        (MIN_PAUSE, MIN_PAUSE)
    );
}
