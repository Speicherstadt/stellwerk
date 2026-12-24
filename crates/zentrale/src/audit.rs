//! Wer die Konfiguration geändert hat: Jede Änderung steht im Verlauf, mit dem Namen des
//! API-Tokens, wenn sie nicht aus dem Browser kam. So lässt sich nachsehen, warum ein Ordner auf
//! einem Gerät fehlt, auch wenn ein Skript oder ein Assistent mitarbeitet.

use crate::app::App;
use crate::model::mode_to_str;
use crate::store::{ChangeEntry, DeviceUpdate, FolderUpdate, ShareChange, now};

/// So viele Freigaben einer Änderung stehen einzeln da, mehr als eine Zahl.
const MAX_SHARES_ONE_BY_ONE: usize = 5;

/// Wer etwas ändert: der Name des API-Tokens, `None` für den Browser.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct By(pub Option<String>);

/// Schreibt die Änderungen in den Verlauf. Gelingt das nicht, gilt die Änderung trotzdem.
async fn note(app: &App, by: &By, entries: &[ChangeEntry<'_>]) {
    for entry in entries {
        if let Err(err) = app.store().add_change(now(), by.0.as_deref(), *entry).await {
            tracing::warn!(%err, "could not log a change");
        }
    }
}

pub async fn shares(app: &App, by: &By, changes: &[ShareChange]) {
    if changes.len() > MAX_SHARES_ONE_BY_ONE {
        let count = changes.len().to_string();
        return note(app, by, &[ChangeEntry::new("shares", &count)]).await;
    }
    let entries: Vec<_> = changes
        .iter()
        .map(|change| ChangeEntry {
            device: Some(&change.device_id),
            folder: Some(&change.folder_id),
            ..ChangeEntry::new("share", change.mode.map_or("off", mode_to_str))
        })
        .collect();
    note(app, by, &entries).await;
}

pub async fn folder_created(app: &App, by: &By, id: &str) {
    let folder = Some(id);
    let entry = ChangeEntry::new("folder_created", "");
    note(app, by, &[ChangeEntry { folder, ..entry }]).await;
}

/// `label` ist der Name vor der Änderung.
pub async fn folder_updated(app: &App, by: &By, id: &str, label: &str, update: &FolderUpdate) {
    let renamed = update.label.as_ref().is_some_and(|new| new.trim() != label);
    let entries: Vec<_> = [
        (renamed, "folder_renamed", label),
        (update.ignore_patterns.is_some(), "folder_ignore", ""),
        (update.versioning.is_some(), "folder_versions", ""),
    ]
    .into_iter()
    .filter(|(changed, _, _)| *changed)
    .map(|(_, kind, text)| ChangeEntry {
        folder: Some(id),
        ..ChangeEntry::new(kind, text)
    })
    .collect();
    note(app, by, &entries).await;
}

/// `name` ist der Name vor der Änderung.
pub async fn device_updated(app: &App, id: &str, name: &str, update: &DeviceUpdate) {
    let renamed = update.name.as_ref().is_some_and(|new| new != name);
    let entries: Vec<_> = [
        renamed.then_some(("device_renamed", name)),
        update.approved.map(|approved| match approved {
            true => ("device_unblocked", ""),
            false => ("device_blocked", ""),
        }),
    ]
    .into_iter()
    .flatten()
    .map(|(kind, text)| ChangeEntry {
        device: Some(id),
        ..ChangeEntry::new(kind, text)
    })
    .collect();
    note(app, &By::default(), &entries).await;
}

/// Was es danach nicht mehr gibt oder keine ID im Verlauf hat, steht mit seinem Namen da:
/// `folder_removed`, `device_removed`, `token_created`, `token_revoked`.
pub async fn named(app: &App, kind: &str, name: &str) {
    note(app, &By::default(), &[ChangeEntry::new(kind, name)]).await;
}
