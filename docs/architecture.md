---
title: "Architecture: how Stellwerk drives Syncthing"
description: >-
  The parts of Stellwerk, how a click becomes files on a device, the agent protocol, pairing and the
  roadmap. The entry point to the design.
---

# Architecture

The parts, how they talk, and how a click becomes files on a device. To use and run Stellwerk, start with the [User guide](user-guide.md) and [Installation](installation.md).

More design pages: [Server internals](architecture-server.md) · [Status, conflicts and versions](architecture-sync.md) · [Agent and engine](architecture-agent.md).

```mermaid
flowchart LR
    subgraph Server
        Z["Stellwerk server (zentrale)<br/>axum · SQLite · web UI"]
        H["Hub Syncthing<br/>data/hub, data/folders"]
        Z -- "engine: REST on 127.0.0.1" --> H
    end
    subgraph "Device (×n)"
        A["Agent"]
        S["Syncthing"]
        A -- "engine: REST on 127.0.0.1" --> S
    end
    B["Browser"] -- "/api, /api/ws" --> Z
    A -- "/api/agent/ws<br/>challenge · hello · desiredState · applied · status" --> Z
    S -- "sync port 22001, TLS" --> H
```

## Parts { #teile }

| Part | What it is |
|---|---|
| **Server** (`crates/zentrale`) | one Rust binary: login, SQLite, desired states with a revision, agent connections, web UI |
| **Hub Syncthing** | on the server's machine, driven by the same code as devices; in every folder, keeps versions |
| **Agent** (`crates/agent`) | on every computer: starts its own Syncthing, applies the desired state, reports status |
| **`protocol`** | messages and desired state; knows only devices, folders, modes and paths |
| **`engine`** | the only crate that knows about Syncthing |

Android phones run Syncthing-Fork without an agent ([Devices without an agent](architecture-server.md#ohne-agent)).

The server never says “create folder X”, always “this is how it should look, revision 42”. Applying is idempotent, so a device that was offline gets the current state.

## From click to files { #vom-klick-zu-den-dateien }

What happens when you set the cell *Photos × Laptop* to **Both** and click **Apply**:

```mermaid
sequenceDiagram
    participant UI as Web UI
    participant Z as Server (zentrale)
    participant H as Hub Syncthing
    participant A as Agent (laptop)
    participant S as Syncthing (laptop)
    UI->>Z: POST /api/shares (draft)
    Z->>Z: one transaction: write shares, revision 42 → 43
    Z->>Z: desired states for hub and devices (pure functions)
    Z->>H: Reconcile: share Photos with laptop
    Z->>A: desiredState, revision 43
    A->>S: Reconcile: create folder Photos at ~/Stellwerk/Photos, peer hub
    A->>Z: applied 43
    S->>H: connect, exchange index, transfer files
    Z-->>UI: update via /api/ws (revision, live status)
```

1. The UI sends the whole draft. The server writes it and bumps the revision in one SQLite transaction, so a revision is always complete.
2. It derives one [desired state](architecture-server.md#soll-zustande) per device and one for the hub. Nothing is diffed against the previous revision.
3. The hub is synced directly; connected agents get their state. An offline one gets the latest when it connects.
4. Each agent's [reconciler](architecture-agent.md#reconciler) makes only the API calls needed and reports `applied` with revision and folder errors.
5. Both Syncthings connect and transfer; their monitors report progress as live status.

## Protocol { #protokoll }

The agent opens a WebSocket to the server (`/api/agent/ws`). Messages are JSON with a `type` field (`crates/protocol/src/messages.rs`).

| Server → agent | Agent → server | Content |
|---|---|---|
| `challenge` | `hello` | a nonce; public key, code, host, OS, versions, device ID, signed |
| `welcome` | | the device's ID on the server |
| `desiredState` | `applied` | revision, peers, folders; answer: folder errors, where replaced ignore patterns are kept |
| | `status` | per folder state, totals, needed, errors; `can_update`, `can_explain`; on change, at most about once a second |
| `waiting` | | LAN pairing: unknown agent without code; its key's fingerprint; the socket stays open |
| `browse` | `listing` | folder picker: directory, parent, subdirectories, home and roots, or why not |
| `search` | `matches` | directories matching every word, shallower first, whether it stopped early |
| `outOfSync` | `outOfSyncFiles` | only with `can_explain`: per file both versions and flags, failures, conflict copies |
| `revert` | `reverted` | only with `can_explain`, Receive only: where copies of the given-up files are |
| `rejected` | | why; the socket closes |

Requests and answers share a request ID. The desired state is always complete, never a diff.

The server pings every 30 seconds, also while approval is pending. After 90 silent seconds it ends the session, so a dropped link (standby, NAT) doesn't stay “online”. The agent's WebSocket library answers pings.

## Pairing { #koppeln }

1. **Code:** **Pair device** makes a one-time code, valid 15 minutes; only its hash is stored.
2. **Script:** the dialog's command fetches the install script of the server's version (`installer/install.sh`, `install.ps1`). It downloads that release's agent.
3. **Join:** `stellwerk-agent join` creates an Ed25519 key and stores server, key and code; `service install` starts the agent.
4. **Hello:** the agent signs the server's challenge, with the code. The server consumes it and creates the device; the agent discards it.
5. **Later:** the agent signs in with its key alone. A blocked device is rejected. `join` with a new code keeps the key, so the server recognizes the device.

Behind your own CA, the command also carries its fingerprint (`--ca-sha256`). `join` fetches `/ca.crt` and keeps it only if it matches, as a k3s join token pins its server's CA.

### LAN pairing, without a code { #lan-pairing }

- **Discovery:** the server announces itself via mDNS as `_stellwerk._tcp`, with the TXT record `url` when `--public-url` is set (`crates/zentrale/src/discovery.rs`).
- **Join:** without `--server`, `join` listens four seconds and takes the one server it finds (`crates/agent/src/discover.rs`).
- **Fingerprint:** the first 8 bytes of the SHA-256 of the public key (`3F2A-91BC-04DE-77A1`).
- **Waiting:** a hello without code gets `waiting` and appears under **Devices → Waiting devices** (`crates/zentrale/src/waiting.rs`).
- **Decision:** **Approve** creates the device; **Reject** turns the key away until a restart. The list is in memory, at most 20.
- **Off:** `--lan-pairing false` turns announcing and waiting off; agents without a code are rejected.

The hub listens on its own port (22001, `--hub-listen`), so a Syncthing already there keeps 22000. Devices dial `--hub-address`; the hub never needs to reach them.

## Roadmap { #roadmap }

Stellwerk is before v1.0. The engine spike, the server with agent, pairing, hub and matrix, and live status, activity, conflicts, versions, ignore patterns and two languages are done.

For distribution, the Docker image, Quadlet, LAN discovery, agent service, Windows installer, CI on three systems and self-update are done.

| Open | Milestone |
|---|---|
| own devices in daily use for a week | MVP, besides the test with 3 nodes and an offline device |
| v1.0 | released via `release.yml` |
