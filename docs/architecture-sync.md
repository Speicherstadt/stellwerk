---
title: "Live status, conflicts and versions"
description: >-
  How Stellwerk reads Syncthing's state, bounds the activity log, resolves conflicts, keeps discarded versions and explains files out of sync.
---

# Status, conflicts and versions

What the hub and the agents read from Syncthing, and how the server changes files. Part of [Architecture](architecture.md).

## Live status { #live-status-und-aktivitat }

The monitor (`engine/src/monitor.rs`) long-polls `/rest/events` and reads `/rest/db/status` for the folders named, at most once a second. It reads every folder after events without one, dropped events, or about 30 seconds, because counting is costly in large folders.

- **Agents** send it as `status`.
- **The hub** also reads who is connected or knocking, and `/rest/db/completion` per folder and device, known from its index even while offline.
- **Receive only:** local changes count as missing on the hub, so agents also send `need_items` and `local_changes`, and the UI shows “In sync, 1,903 local changes”. Older agents don't.
- **Watch errors** (e.g. inotify limit) are sent as `watch_error` and listed under “Needs you”.
- **Browser:** all goes over `/api/ws`, throttled to 300 ms; after the first message only what changed (`api/patch.rs`; with 50 devices and 200 folders the full state is about 2.5 MB).
- **Start:** Syncthing keeps events for a mask only from its first request (lib/api/api.go, `getEventSub`), so the monitor starts with Syncthing.

With very many folders, the throttle is four times what putting the state together takes. A page from before a server update doesn't ask for patches. The status goes into the Query cache; a new revision or online state reloads the overview.

## Activity log { #activity }

- **File changes** on the hub (`RemoteChangeDetected`) come by their own request, so a large sync doesn't push them out of Syncthing's 1,000-event buffer. Counted per device and folder over 30 seconds.
- **Configuration changes** carry the API token's name, `null` for the browser (`audit.rs`). More than five shares at once are one entry, as are more than five conflicts.
- **Also logged:** pairings, connections, a deleted server copy, a revert, an agent update, a new pairing code (without the code).
- **Hub errors:** after three refusals in a row, once until the hub reaches its state again, at most 21, and again after a restart (`hub_troubles.rs`).
- **Bounded:** 1,000 characters per text, 20 of a device's errors plus a count, pruned to a year and 50,000 entries (`store/events.rs`).
- **No repeats:** the database remembers reported errors and conflicts across restarts (`activity.rs`, `store/conflicts.rs`). An unmounted folder keeps its entries.
- **Reconnects:** an agent back before its old connection counted as lost is not logged as offline.
- **Last seen:** written on connect, apply and disconnect, and every minute, without a new revision (`presence.rs`).

## What is watched besides { #watched }

- **Webhook:** each notice is its own task with a 10 s timeout; away devices are kept in memory ([format](reference.md#webhook), `webhook.rs`).
- **Stopped folders:** reported when two checks a minute apart find one, once until it runs again (`stopped.rs`, in memory).
- **Disk space** where the hub keeps folders is checked every minute. Low space goes once into the activity log and to the webhook, until there is enough again, and once more after a restart (`disk.rs`).
- **Apply errors** stay in memory until the next `applied` and are part of the live status.

## Conflicts { #konflikte-und-versionen }

The hub has every folder in full, so conflicts and versions are handled there, and Syncthing carries the result to every device (`engine/src/files.rs`, `zentrale/src/files.rs`).

- **Names:** `name.sync-conflict-YYYYMMDD-HHMMSS-<short ID>.ext` (lib/model/folder_sendrecv.go).
- **Search:** every 30 seconds, less often when slow; temporary files are skipped, symbolic links neither listed nor read. One search at a time.
- **Resolve:** on the hub's disk, then only changed files are rescanned (`sub` of `/rest/db/scan`) in the background.
- **Keep current / copy / both:** the copy or the current file goes to the versions; “both” renames the copy to `name.<device>.ext`.
- **Where discarded files go:** `.stversions` with Syncthing's naming (lib/versioner/util.go). A directory in the original's place is never moved; keeping the copy then fails.

??? note "Time zones in version names"

    The names carry local time without a zone (`ParseInLocation(…, time.Local)`). The server uses the hub's zone, reading `TZ` as Go does; without it `/etc/localtime`, in the Docker image UTC (`local_time.rs`).

## Versions { #versions }

The hub keeps staggered versions, one year for a new folder. `versioning` sets another age (`{ "type": "staggered", "max_age_days": 30 }`) or `{ "type": "none" }`; then the list is empty (lib/model/model.go, `errNoVersioner`).

- **List and restore:** `/rest/folder/versions`; restoring many files archives each current one first.
- **Deleted:** the folder has no regular file at the path, or only through a linked directory.
- **Checks before restoring:** the version must still be in `.stversions`, and no directory on the way may be a symbolic link.
- **One lock per folder** for resolving and restoring, in its own task, so an abandoned request still finishes (`folder_locks.rs`).
- **View and download** read `.stversions` directly; neither goes through a symbolic link (`versions.rs`).

### Discarded versions are kept { #kept-versions }

Staggered versioning deletes versions too close together (lib/versioner/staggered.go, `toRemove`), so a discarded one could vanish after an hour.

So before replacing the current file, the server links or copies it to `.stversions/.stellwerk-kept/<time>/<path>` (`engine::files::keep_discarded`). As its path's only version it stays until the maximum age.

- A restore copies it where Syncthing looks, so editing the restored file never changes it.
- Its time is a free past second, since Syncthing overwrites a version of the same second.
- A folder without versions gets no copy. A version that can't be prepared is named; others are restored.
- `.env~TAG` files, as Stellwerk up to 0.5.0 archived them, are found too.

## Files that are not in sync { #why-not-100 }

`GET /api/folders/{id}/devices/{device}/why` asks the hub what is missing (`/rest/db/remoteneed`) and, if the device is online with `can_explain`, the agent (`outOfSync`).

- **Agent** (`engine::out_of_sync::collect`): need list, local changes of receive-only folders, failed files, conflict copies, both versions via `/rest/db/file`.
- **Limits:** 500 single lookups, else marked cut; local changes come first; 5,000 files per answer.
- **Reason per file** (`why.rs`, pure): transferring, waiting, deletion pending, just finished, kept local, deleted locally, only on the device, ignored, failed.
- **Newer version:** by modification time, as Syncthing settles conflicts (lib/protocol/bep_fileinfo.go, `WinsConflict`). Without the agent, the hub's view.

## Revert { #revert }

`POST …/revert` runs `/rest/db/revert` on the device, which replaces local changes and deletes files only the device has (lib/model/folder_recvonly.go). Devices keep no versions, so that would be lost.

- **First** every changed or added file is linked or copied into `.stversions`, a symbolic link as a link; Syncthing never syncs it.
- **Then** the changes are listed again; it reverts only when every listed file has its copy.
- **Missing file:** rescanned; if still listed, nothing is reverted and an error is reported.
- **One revert per folder** at a time.

Setting the device to **Both** instead sends its versions, newer wins. Both ways are tested against the pinned Syncthing (`engine/tests/out_of_sync.rs`, `zentrale/tests/why.rs`).
