//! Wiederherstellen und Umzug: Eine Zentrale startet mit gesicherten Daten neu, und auf den
//! Geräten geht dabei keine Datei verloren.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use common::{Agent, options, pair_agent, start_agent, wait_for, wait_for_file};
use stellwerk_protocol::FolderMode;
use stellwerk_zentrale::server::{Options, Running, start};
use stellwerk_zentrale::store::{ShareChange, now};
use tempfile::TempDir;

/// So lange darf der Hub nach dem Wiederherstellen Falsches verteilen, bevor der Test hinsieht.
const SETTLE: Duration = Duration::from_secs(12);

/// Eine Zentrale mit den Geräten `a` und `b`, die beide `docs` abgleichen. Gestoppt, wenn ein Test
/// ihre Dateien ändert: Offene Sitzungen enden erst mit dem Prozess, hier also mit dem Agenten.
struct Setup {
    tmp: TempDir,
    options: Options,
    addr: std::net::SocketAddr,
    /// Syncthings Ordner-ID, zugleich der Name des Verzeichnisses auf dem Hub.
    folder: String,
    running: Option<(Running, [Agent; 2])>,
}

impl Setup {
    async fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let options = options(tmp.path()).await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let zentrale = start(&options, listener).await.unwrap();
        let agents = [
            pair_agent(&zentrale, tmp.path().join("a")).await,
            pair_agent(&zentrale, tmp.path().join("b")).await,
        ];
        let mut setup = Self {
            addr: zentrale.addr,
            tmp,
            options,
            folder: String::new(),
            running: Some((zentrale, agents)),
        };
        setup.folder = setup.share("docs").await;
        setup
    }

    fn zentrale(&self) -> &Running {
        &self.running.as_ref().unwrap().0
    }

    /// Ein Ordner auf beiden Geräten, unter `<gerät>-<name>`.
    async fn share(&self, name: &str) -> String {
        let app = &self.zentrale().app;
        let devices = wait_for("both devices", || async {
            let devices = app.store().config().await.ok()?.devices;
            (devices.len() == 2).then_some(devices)
        })
        .await;
        let folder = app.store().create_folder(name, now()).await.unwrap();
        let shares: Vec<_> = devices
            .iter()
            .map(|device| ShareChange {
                folder_id: folder.id.clone(),
                device_id: device.id.clone(),
                mode: Some(FolderMode::SendReceive),
                path: Some(self.dir(&device.name, name).to_string_lossy().into_owned()),
            })
            .collect();
        app.store().apply_shares(&shares).await.unwrap();
        app.changed().await.unwrap();
        for device in ["a", "b"] {
            let marker = self.dir(device, name).join(".stfolder");
            wait_for("the folder on the device", || async {
                marker.exists().then_some(())
            })
            .await;
        }
        folder.syncthing_folder_id
    }

    fn dir(&self, device: &str, folder: &str) -> PathBuf {
        self.tmp.path().join(format!("{device}-{folder}"))
    }

    fn file(&self, device: &str, name: &str) -> PathBuf {
        self.dir(device, "docs").join(name)
    }

    fn data(&self) -> &Path {
        &self.options.data_dir
    }

    fn on_hub(&self, name: &str) -> PathBuf {
        self.data().join("folders").join(&self.folder).join(name)
    }

    /// Schreibt eine Datei auf `a` und wartet, bis sie über den Hub auf `b` ist.
    async fn write(&self, name: &str, contents: &str) {
        std::fs::write(self.file("a", name), contents).unwrap();
        wait_for_file(&self.on_hub(name), contents).await;
        wait_for_file(&self.file("b", name), contents).await;
    }

    async fn stop(&mut self) {
        let (zentrale, [a, b]) = self.running.take().unwrap();
        a.stop().await;
        b.stop().await;
        zentrale.stop().await.unwrap();
    }

    async fn try_start(&self) -> anyhow::Result<Running> {
        let listener = tokio::net::TcpListener::bind(self.addr).await.unwrap();
        start(&self.options, listener).await
    }

    async fn start(&mut self) {
        let zentrale = self.try_start().await.unwrap();
        let agents = [
            start_agent(self.tmp.path().join("a")).await,
            start_agent(self.tmp.path().join("b")).await,
        ];
        self.running = Some((zentrale, agents));
    }

    /// Das Datenverzeichnis ist verloren; was darin war, liegt danach im zurückgegebenen.
    fn lose_data(&self) -> PathBuf {
        let lost = self.tmp.path().join("lost");
        std::fs::rename(self.data(), &lost).unwrap();
        lost
    }

    fn assert_on_devices(&self, files: &[(&str, &str)]) {
        for (name, contents) in files {
            for device in ["a", "b"] {
                let found = std::fs::read_to_string(self.file(device, name)).ok();
                assert_eq!(found.as_deref(), Some(*contents), "{name} on {device}");
            }
        }
    }
}

/// Wie `cp -a` und `tar` mit den Zeiten der Dateien: Haben Hub und Gerät verschiedene Stände, wird
/// der jüngere der gültige und der andere eine Konfliktkopie.
fn copy_all(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_all(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), &to).unwrap();
            let modified = entry.metadata().unwrap().modified().unwrap();
            let copy = std::fs::File::options().write(true).open(&to).unwrap();
            copy.set_modified(modified).unwrap();
        }
    }
}

fn backup(data: &Path, target: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_stellwerk"))
        .arg("--data-dir")
        .arg(data)
        .arg("backup")
        .arg(target)
        .output()
        .unwrap()
}

fn assert_private(dir: &Path) {
    #[cfg(unix)]
    for (path, mode) in [
        ("", 0o700),
        ("hub", 0o700),
        ("stellwerk.db", 0o600),
        ("hub/cert.pem", 0o600),
        ("hub/key.pem", 0o600),
    ] {
        use std::os::unix::fs::PermissionsExt;
        let found = std::fs::metadata(dir.join(path)).unwrap().permissions();
        assert_eq!(found.mode() & 0o777, mode, "{path}");
    }
    let hub = std::fs::read_dir(dir.join("hub")).unwrap().count();
    assert_eq!(hub, 2, "only the identity of the hub");
}

/// Die Sicherung entsteht im laufenden Betrieb und ist älter als die Dateien auf den Geräten; vom
/// Hub fehlen die Ordner oder sind noch älter.
#[tokio::test(flavor = "multi_thread")]
async fn a_backup_from_the_command_brings_the_server_back_without_losing_files() {
    let mut setup = Setup::new().await;
    setup.write("plan.txt", "sunday").await;
    let old_folders = setup.tmp.path().join("folders-sunday");
    copy_all(&setup.data().join("folders"), &old_folders);
    setup.write("plan.txt", "a longer text from monday").await;
    setup.write("monday.txt", "new").await;

    let target = setup.tmp.path().join("backup");
    let made = backup(setup.data(), &target);
    assert!(made.status.success(), "{made:?}");
    assert_private(&target);
    assert!(!backup(setup.data(), &target).status.success(), "twice");

    setup.write("tuesday.txt", "after the backup").await;
    let hub_id = setup.zentrale().app.hub().syncthing_id.clone();
    let files = [
        ("plan.txt", "a longer text from monday"),
        ("monday.txt", "new"),
        ("tuesday.txt", "after the backup"),
    ];
    for (round, folders) in [("without", None), ("older", Some(&old_folders))] {
        setup.stop().await;
        std::fs::remove_dir_all(setup.data()).unwrap();
        copy_all(&target, setup.data());
        if let Some(folders) = folders {
            copy_all(folders, &setup.data().join("folders"));
        }
        setup.start().await;
        assert_eq!(setup.zentrale().app.hub().syncthing_id, hub_id);
        for (name, contents) in files {
            wait_for_file(&setup.on_hub(name), contents).await;
        }
        setup.write(&format!("{round}.txt"), "still syncing").await;
        setup.assert_on_devices(&files);
    }
    setup.stop().await;
}

/// Eine Sicherung, wie die Doku sie bis v0.5.0 beschrieb: Datenbank und ganzes `hub/` samt Index,
/// ohne `folders/`. Der Start hält an, statt die Dateien für gelöscht zu halten, und die Schritte
/// der Doku bringen alles zurück.
#[tokio::test(flavor = "multi_thread")]
async fn an_old_backup_with_the_index_stops_instead_of_deleting() {
    let mut setup = Setup::new().await;
    setup.write("plan.txt", "v1").await;
    setup.stop().await;
    let lost = setup.lose_data();
    std::fs::create_dir(setup.data()).unwrap();
    std::fs::copy(lost.join("stellwerk.db"), setup.data().join("stellwerk.db")).unwrap();
    copy_all(&lost.join("hub"), &setup.data().join("hub"));

    // Auch beim zweiten Mal, und auch wenn eine ältere Version `folders/` schon angelegt hat.
    for _ in 0..2 {
        let refused = setup.try_start().await.err().expect("it stops").to_string();
        assert!(refused.contains("#hub-folders-missing"), "{refused}");
        std::fs::create_dir_all(setup.data().join("folders")).unwrap();
    }

    // docs/troubleshooting.md: in `hub/` nur die Identität lassen.
    let hub = setup.data().join("hub");
    for entry in std::fs::read_dir(&hub).unwrap().map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(path).unwrap();
        } else if path.extension().is_none_or(|kind| kind != "pem")
            || path.ends_with("https-key.pem")
        {
            std::fs::remove_file(path).unwrap();
        }
    }
    setup.start().await;
    wait_for_file(&setup.on_hub("plan.txt"), "v1").await;
    setup.write("later.txt", "still syncing").await;
    setup.assert_on_devices(&[("plan.txt", "v1")]);
    setup.stop().await;
}

/// Ein einzelnes Laufwerk fehlt: Die übrigen Ordner laufen weiter, der fehlende steht, und wenn er
/// wieder da ist, geht es dort weiter, wo es aufgehört hat.
#[tokio::test(flavor = "multi_thread")]
async fn one_missing_folder_is_stopped_and_the_others_go_on() {
    let mut setup = Setup::new().await;
    let photos = setup.share("photos").await;
    std::fs::write(setup.dir("a", "photos").join("sea.txt"), "sea").unwrap();
    wait_for_file(&setup.dir("b", "photos").join("sea.txt"), "sea").await;
    setup.write("plan.txt", "v1").await;
    setup.stop().await;
    let (mounted, away) = (
        setup.data().join("folders").join(&photos),
        setup.tmp.path().join("unmounted"),
    );
    std::fs::rename(&mounted, &away).unwrap();

    setup.start().await;
    setup.write("plan.txt", "v2, longer").await;
    tokio::time::sleep(SETTLE).await;
    assert!(!mounted.exists(), "nothing is written beside the drive");
    for device in ["a", "b"] {
        assert!(setup.dir(device, "photos").join("sea.txt").exists());
    }
    setup.stop().await;

    std::fs::rename(&away, &mounted).unwrap();
    setup.start().await;
    std::fs::write(setup.dir("a", "photos").join("hill.txt"), "hill").unwrap();
    wait_for_file(&setup.dir("b", "photos").join("hill.txt"), "hill").await;
    setup.stop().await;
}

/// Umzug mit allen Daten an einen anderen Ort und auf einen anderen Hub-Port; die Geräte folgen,
/// weil sie die neue Adresse mit dem Soll-Zustand bekommen.
#[tokio::test(flavor = "multi_thread")]
async fn a_moved_server_syncs_from_the_new_place_and_port() {
    let mut setup = Setup::new().await;
    setup.write("plan.txt", "v1").await;
    setup.stop().await;

    let before = setup.options.clone();
    setup.options = options(&setup.tmp.path().join("new-server")).await;
    copy_all(&before.data_dir, setup.data());
    std::fs::remove_dir_all(&before.data_dir).unwrap();
    assert_ne!(before.hub_listen, setup.options.hub_listen);

    setup.start().await;
    let connect = |address: &str| {
        tokio::net::TcpStream::connect(address.trim_start_matches("tcp://").to_string())
    };
    wait_for("the hub on its new port", || async {
        connect(&setup.options.hub_listen).await.ok()
    })
    .await;
    wait_for("the hub to leave its old port", || async {
        connect(&before.hub_listen).await.is_err().then_some(())
    })
    .await;
    setup.write("later.txt", "still syncing").await;
    setup.assert_on_devices(&[("plan.txt", "v1")]);
    setup.stop().await;
}

/// Ein sauber beendeter Server lässt eine Datenbank zurück, die ohne `-wal` vollständig ist.
#[tokio::test(flavor = "multi_thread")]
async fn after_a_stop_the_database_is_one_complete_file() {
    let mut setup = Setup::new().await;
    // Hält die Datenbank, wie eine offene Sitzung es täte.
    let app = setup.zentrale().app.clone();
    setup.stop().await;
    assert!(!setup.data().join("stellwerk.db-wal").exists());
    drop(app);
}
