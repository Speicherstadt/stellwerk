use super::*;

fn error(folder: &str, message: &str) -> ApplyError {
    ApplyError {
        folder: Some(folder.into()),
        message: message.into(),
    }
}

#[test]
fn errors_are_the_same_in_any_order() {
    let (a, b) = (error("a", "full"), error("b", "full"));
    assert!(same_errors(
        &[a.clone(), b.clone()],
        &[b.clone(), a.clone()]
    ));
    assert!(!same_errors(&[a.clone(), b], std::slice::from_ref(&a)));
    assert!(!same_errors(&[], std::slice::from_ref(&a)));
    assert!(!same_errors(&[error("a", "read-only")], &[a]));
}

/// 10 s und dann doppelt, höchstens eine Stunde.
#[test]
fn the_pauses_after_failures_grow_up_to_an_hour() {
    let syncthing = Client::new("http://127.0.0.1:9".parse().unwrap(), "unused");
    let mut applying = Applying::new(syncthing, Path::new("unused"), Duration::from_secs(10));
    let pauses: Vec<u64> = (0..11)
        .map(|_| {
            let retry = applying.next_retry();
            applying.retry = Some(retry);
            retry.pause.as_secs()
        })
        .collect();
    assert_eq!(
        pauses,
        [10, 20, 40, 80, 160, 320, 640, 1280, 2560, 3600, 3600]
    );
}

/// On Fedora Atomic systems such as Bazzite `/home` is a link to `/var/home`: the same
/// folder has two spellings, and the program writing the list may use the other one.
#[cfg(unix)]
#[test]
fn a_path_through_a_link_still_lies_in_its_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let real = tmp.path().join("var").join("home");
    let games = real.join("t").join("Games");
    std::fs::create_dir_all(&games).unwrap();
    std::fs::write(games.join("x.sav"), "save").unwrap();
    let link = tmp.path().join("home");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let state = DesiredState {
        folders: vec![stellwerk_protocol::Folder {
            id: "games".into(),
            label: "Games".into(),
            path: games.to_str().unwrap().into(),
            mode: stellwerk_protocol::FolderMode::SendReceive,
            shared_with: vec![],
            versioning: stellwerk_protocol::Versioning::None,
            ignore_patterns: vec![],
        }],
        ..DesiredState::default()
    };
    let list = format!("{}\n", link.join("t").join("Games").join("x.sav").display());
    let merged = with_lists(&state, &list);
    assert_eq!(merged.folders[0].ignore_patterns, vec!["/x.sav"]);
}
