use super::*;

#[test]
fn seed_config_listens_where_told_and_reports_nothing() {
    let xml = seed_config("tcp://127.0.0.1:41000", false);
    assert!(xml.contains("<listenAddress>tcp://127.0.0.1:41000</listenAddress>"));
    assert!(xml.contains("<globalAnnounceEnabled>false</globalAnnounceEnabled>"));
    assert!(xml.contains("<urAccepted>-1</urAccepted>"));
    assert!(xml.contains("<autoUpgradeIntervalH>0</autoUpgradeIntervalH>"));
}

#[test]
fn free_ports_are_never_the_standard_ones() {
    for _ in 0..20 {
        assert!(!STANDARD_PORTS.contains(&free_port().unwrap()));
    }
}

/// Beide Ports sind frei, bis Syncthing sie öffnet; derselbe zweimal hieße, dass es nicht startet.
#[test]
fn the_api_never_gets_the_port_syncthing_listens_on() {
    let config = "<options>
        <listenAddress>tcp://127.0.0.1:41000</listenAddress>
        <listenAddress>quic://0.0.0.0:41001</listenAddress>
        <listenAddress>default</listenAddress>
    </options>";
    let taken = listen_ports(config, "tcp://0.0.0.0:41002");
    assert_eq!(taken, [41000, 41001, 41002]);
    let fresh = seed_config("tcp://127.0.0.1:41000", false);
    assert_eq!(listen_ports(&fresh, "default"), [41000]);
    let mut offered = [41000, 41001, 41002, 41003].into_iter();
    let port = api_port(&taken, || Ok(offered.next().unwrap()));
    assert_eq!(port.unwrap(), 41003);
}

/// Der Dienst kann stoppen, bevor jemand auf das Ende wartet: Wer das Signal erst beim ersten
/// Warten abfängt, stirbt daran, statt sauber zu enden.
#[cfg(unix)]
#[tokio::test]
async fn a_stop_before_anyone_waits_is_not_lost() {
    for name in ["-TERM", "-INT"] {
        let shutdown = shutdown_signal();
        let own = std::process::id().to_string();
        let sent = std::process::Command::new("kill")
            .args([name, &own])
            .status();
        assert!(sent.unwrap().success());
        let ended = tokio::time::timeout(std::time::Duration::from_secs(10), shutdown).await;
        assert!(ended.is_ok(), "{name}");
    }
}

#[test]
fn api_keys_are_random() {
    assert_ne!(random_key(), random_key());
    assert_eq!(random_key().len(), 32);
}

/// Dauert eine Migration der Datenbank länger als 5 s, antwortet Syncthing auf jeden Pfad mit
/// 200 und diesem Text (cmd/syncthing/main.go, `migratingAPI`); die API gibt es da noch nicht.
#[tokio::test]
async fn the_page_shown_during_a_migration_is_not_the_api() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        for body in [
            "*** Database migration in progress ***\n\n",
            r#"{"ping":"pong"}"#,
        ] {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = socket.read(&mut [0; 1024]).await.unwrap();
            let length = body.len();
            let head =
                format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n");
            socket.write_all(head.as_bytes()).await.unwrap();
            socket.write_all(body.as_bytes()).await.unwrap();
        }
    });
    let client = Client::new(url.parse().unwrap(), "key");
    assert!(client.ping().await.is_err(), "the page of the migration");
    client.ping().await.unwrap();
}

/// Ein Shell-Skript an der Stelle von Syncthing. Die Shell schreibt es, damit in diesem Prozess
/// keine Datei zum Schreiben offen ist, während ein anderer Test ein Programm startet (sonst
/// „Text file busy“).
#[cfg(unix)]
fn fake_syncthing(dir: &Path, script: &str) -> PathBuf {
    let binary = dir.join("syncthing");
    let written = std::process::Command::new("sh")
        .args([
            "-c",
            r#"printf '%s\n' '#!/bin/sh' "$1" > "$0" && chmod +x "$0""#,
        ])
        .arg(&binary)
        .arg(script)
        .status()
        .unwrap();
    assert!(written.success());
    binary
}

/// Eine Migration der Datenbank läuft, bevor es die API gibt; wer Syncthing dabei beendet,
/// macht sie rückgängig.
#[cfg(unix)]
#[tokio::test(start_paused = true)]
async fn a_syncthing_that_still_runs_gets_half_an_hour() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let options =
        SpawnOptions::isolated(fake_syncthing(dir.path(), "exec sleep 3600"), home).unwrap();
    let starting = start(&options);
    tokio::pin!(starting);
    let early = tokio::time::timeout(Duration::from_secs(29 * 60), &mut starting).await;
    assert!(early.is_err(), "gave up early: {early:?}");
    let late = tokio::time::timeout(Duration::from_secs(2 * 60), &mut starting).await;
    assert!(matches!(late, Ok(Err(Error::Startup(_)))), "{late:?}");
}

#[cfg(unix)]
#[tokio::test]
async fn a_syncthing_that_exits_fails_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let options = SpawnOptions::isolated("false".into(), dir.path().join("home")).unwrap();
    let ended = tokio::time::timeout(Duration::from_secs(20), start(&options)).await;
    let Ok(Err(Error::Startup(reason))) = ended else {
        panic!("{ended:?}");
    };
    assert!(reason.contains("exited with"), "{reason}");
}

/// Der Rest eines Stromausfalls beim allerersten Start: Syncthing käme damit nie hoch.
#[cfg(unix)]
#[tokio::test]
async fn an_empty_config_is_written_again() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.xml");
    std::fs::write(&config, "").unwrap();
    let options = SpawnOptions::isolated("false".into(), home.path().into()).unwrap();
    start(&options).await.unwrap_err();
    let written = std::fs::read_to_string(&config).unwrap();
    assert!(written.contains(&options.listen_address), "{written}");
}

/// Bis Syncthing den Port öffnet, kann ihn ein anderes Programm genommen haben.
#[tokio::test]
async fn an_api_port_taken_in_between_is_replaced() {
    let cache = std::env::var_os("STELLWERK_SYNCTHING_CACHE").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.syncthing-cache"),
        PathBuf::from,
    );
    let binary = crate::download::ensure_syncthing(&cache).await.unwrap();
    let home = tempfile::tempdir().unwrap();
    let options = SpawnOptions::isolated(binary, home.path().into()).unwrap();
    let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut taken = Some(other.local_addr().unwrap().port());
    let started = start_with(&options, || taken.take().map_or_else(free_port, Ok)).await;
    started.unwrap().stop().await.unwrap();
}

/// Bis es endet, schreibt Syncthing noch je Ordner eine Zeile: Bei vielen steht der Grund nicht mehr
/// in dem Ende des Logs, das die Meldung zeigt.
#[cfg(unix)]
#[tokio::test]
async fn a_taken_api_port_is_noticed_behind_many_lines_and_given_up_on_in_the_end() {
    let dir = tempfile::tempdir().unwrap();
    let script = r#"
address=${STGUIADDRESS#http://}
echo "$address" >> "$0.ports"
echo "ERR Failed to start API (error=\"listen tcp $address: bind: address already in use\")"
printf 'INF Ready to synchronize %05000d\n' 0
exit 1"#;
    let binary = fake_syncthing(dir.path(), script);
    let options = SpawnOptions::isolated(binary.clone(), dir.path().join("home")).unwrap();
    // Unter den Ports, aus denen `isolated` zufällig einen für Verbindungen nimmt.
    let mut ports = 23000..;
    let ended = start_with(&options, || Ok(ports.next().unwrap())).await;
    assert!(matches!(ended, Err(Error::Startup(_))), "{ended:?}");
    let tried = std::fs::read_to_string(binary.with_extension("ports")).unwrap();
    let expected: Vec<_> = (23000..23005).map(|p| format!("127.0.0.1:{p}")).collect();
    assert_eq!(tried.lines().collect::<Vec<_>>(), expected);
}
