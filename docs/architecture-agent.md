---
title: "Agent and engine: how Syncthing is run"
description: >-
  How the agent starts Syncthing, reconnects, applies the desired state, runs as a service and updates
  itself, and how the engine's reconciler works.
---

# Agent and engine

The agent (`crates/agent`) runs on each computer; the engine (`crates/engine`) is all that knows Syncthing. Part of [Architecture](architecture.md).

## Agent { #agent }

`stellwerk-agent run` loads `agent.json`, starts its Syncthing (downloading the pinned release once), starts the monitor and connects.

- **Heartbeat:** ping every 30 s; after 90 s of silence the connection is lost. Connecting and sending have the same limit.
- **Reconnect:** after 1 s, doubling to 30 s, reset on `welcome`; after `rejected`, a minute.
- **Server unreachable:** Syncthing keeps running, so syncing with the hub continues.
- **Syncthing exits:** it runs with `--no-restart`; agent or server exit too and the service manager restarts both.
- **Slow start:** after an update Syncthing may migrate databases; the engine waits up to 30 minutes (`process.rs`).
- **Log:** piped into `stellwerk-syncthing.log`, a new file at 10 MB (`process/output_log.rs`).

### Applying the desired state { #applying }

It runs beside the connection, so a slow Syncthing doesn't hold up the heartbeat (`applying.rs`). Only the newest waiting state follows. After errors it retries from 10 s, doubling to an hour, and reports `applied` only on changed errors.

Before applying, exclusions from `ignore.d/` become anchored patterns (`local_ignores.rs`; see [Reference](reference.md#exclusions-from-other-programs)). An unreadable list is an error, never an empty one.

### Folder picker and search { #browse }

`browse.rs` lists subdirectories; `search.rs` goes breadth-first and matches every word as a word start, in order. It skips hidden directories and links and stops after 8 levels, 50 matches or 10 s.

Both run outside the async runtime, so a dead network drive doesn't block the agent or its shutdown. An agent that doesn't know a request leaves it unanswered; the server says to update it.

### The network side { #listening }

The device's Syncthing listens on a random port on all interfaces, with discovery, relays and NAT off. It dials the hub; the hub only accepts.

## Service { #service }

`service install` writes a definition for its binary and data directory, then (re)starts the agent (`crates/agent/src/service`).

| System | Definition | Started with |
|---|---|---|
| Linux | systemd user unit, `Restart=on-failure` | `systemctl --user enable`, `restart` |
| macOS | launchd agent with `RunAtLoad`, `KeepAlive` | `launchctl bootout`, `bootstrap gui/<uid>` |
| Windows | Task Scheduler task at logon and every minute, starts `stellwerk-agent-background.exe` unless it runs | stop file, `schtasks /Create /XML`, `/Run` |

??? note "Windows: stopping, restarting and leftover Syncthing"

    - A task can't be signalled, so uninstall and reinstall write a `stop` file, disable the task and wait for the agent to exit.
    - The minute trigger restarts after updates and crashes (`RestartOnFailure` isn't relied on). After a self-update the agent refreshes the task, unless someone disabled it.
    - A lock file gives a data directory to one agent. A new one ends a leftover Syncthing only if its program and `--home` are in its directory and its old agent is gone.

On Linux and macOS the service manager ends both. A foreground agent that was killed leaves a Syncthing that ends with its next log line (SIGPIPE). The engine never ends a Syncthing it didn't start.

## Self-update { #self-update }

- One time limit covers the whole update, below the server's; requests run one after the other.
- The old program stays beside the new one; `update.json` records versions and starts.
- A new version that ends on its own five times in a row is replaced by the old one. Each time, it ran neither five minutes nor a minute past `welcome`. An unreachable server or a stop doesn't count.
- No way back across Syncthing versions. After going back it updates only when asked, so there is no loop.

## Status and tray { #status-tray }

`status.rs` holds connection, folder names and apply errors; `health.rs` and `text.rs` turn them into states and texts, shared by tray and `status`.

- **`status.json`** is written on change and every minute; older than three minutes means a crashed agent.
- **Tray** (Linux, `tray/`): a StatusNotifierItem with dbusmenu on zbus, registering whenever a panel appears.
- **No `Activate`:** GNOME's extension and Plasma before 6.4 handle menu-only items badly otherwise.
- Without session bus or panel, the agent runs without it.

## Engine { #engine }

| Module | Does |
|---|---|
| `pin` | the pinned Syncthing version and each archive's SHA-256 |
| `download` | fetches once into a cache, verifies, extracts binary and license |
| `process` | starts Syncthing with own `--home`, API on 127.0.0.1, random port and key; no auto-upgrade or usage reporting |
| `client` | Syncthing's REST API |
| `reconcile` | pure: actual configuration and desired state to API calls |
| `apply` | runs the calls; the only side effects |
| `monitor` | events, folder status, completion, incoming changes |
| `files` | conflict copies and versions on disk |
| `out_of_sync` | files keeping a folder incomplete; revert with copies |
| `peers` | other Syncthings: connections, knocks, ID check |
| `device_id` | pure check and normal form of a device ID |

## Reconciler { #reconciler }

1. Read `GET /rest/config` and the own device ID.
2. Add missing devices and folders, change differing ones, remove unwanted ones, never the own device.
3. Write with `PUT`/`DELETE` to `/rest/config/…`, devices before folders, then ignore patterns via `/rest/db/ignores` where they differ.

The reconciler changes only configuration; removing a folder leaves its files. A folder with a new path is removed and added again, so old files don't count as deleted.

- **New folders** are added paused and unshared, and started once patterns are written, so nothing excluded is scanned. A failed step is retried later; until then the folder shows an error.
- **Patterns** are always written for a new folder, even none, so a stray `.stignore` can't stay in effect. Blank lines and surrounding space don't count.
- **An existing `.stignore`** is first copied to `replaced-ignores/` (`apply/keep_ignores.rs`); if that fails, the folder is not added.
- **Invalid patterns:** Syncthing answers `200` with an `error` and stops the folder; the engine reports it and retries.
- **Paused by hand?** It is started again: Stellwerk has no pausing. A running folder is never paused.

??? note "Older agents and lost connections"

    Agents up to v0.5.1 don't know `paused`, but start a waiting folder once they see its devices. The agent reports a kept copy once; if the connection drops then, only its log and the directory show it.

| Mode | Syncthing folder type |
|---|---|
| Both | `sendreceive` |
| Send only | `sendonly` |
| Receive only | `receiveonly` |
| Off | folder not present on the device |
