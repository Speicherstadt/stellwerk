---
title: "Server internals: data model, API, MCP"
description: >-
  The Stellwerk server: SQLite tables, login and REST endpoints, how desired states are derived,
  Android phones, the MCP server and the web UI.
---

# Server internals

How the server (`crates/zentrale`) stores, serves and derives what devices get. The bigger picture: [Architecture](architecture.md).

## Data model { #datenmodell }

SQLite with migrations embedded in the binary (`crates/zentrale/migrations`).

| Table | Columns |
|---|---|
| `devices` | id, name, kind, os, public_key, syncthing_id, agent_version, syncthing_version, approved, created_at, last_seen, applied_rev, apply_errors, managed |
| `folders` | id, label, syncthing_folder_id, ignore_patterns, versioning, encrypted_on_hub, created_at |
| `shares` | folder_id, device_id, mode, path (no row = “off”) |
| `reported_conflicts` | folder_id, path of the conflict copy, as long as it exists |
| `enrollments` | code_hash, expires_at, used_at, device_id |
| `config_rev` | a revision number, bumped in the same transaction as every change |
| `events` | at, device, folder, kind, text, token: the name of the API token that changed the configuration (activity log) |
| `admin`, `sessions` | login |
| `api_tokens` | id, name, scope, token_hash, created_at, last_used_at |

- `apply_errors`: the device's reported errors, as long as it has them.
- `managed = 0`: a phone without an agent. Its `public_key` is `syncthing:<device ID>`, which no agent can sign with.

## Login and API { #login-and-api }

One admin with an argon2id password, set with `stellwerk set-password`. Login sets an `HttpOnly`, `SameSite=Strict` cookie (`Secure` behind HTTPS) and returns a CSRF token for `X-CSRF-Token`. Only hashes of sessions and codes are stored.

Scripts use `Authorization: Bearer stw_…` without CSRF (`api/access.rs`). **Read** may call the endpoints marked R, **Manage** also M. Others answer `403` to a token. A new password revokes every token.

| Endpoint | Does | Token |
|---|---|---|
| `GET /api/health` | `200` if database and hub Syncthing answer, otherwise `503`; no login | |
| `GET /api/session`, `POST /api/login`, `POST /api/logout` | login status, sign in, sign out | |
| `GET /api/overview` | revision, hub, devices (with online state), folders, shares | R |
| `POST /api/folders`, `PATCH /api/folders/{id}` | create; rename, set ignore patterns or `versioning` (browser only); `400` for an empty, too long or taken name | M |
| `DELETE /api/folders/{id}` | remove a folder; `?hubCopy=delete` also the hub's copy, within 30 s, otherwise it stays a leftover; answers `hubCopyDeleted` | |
| `GET /api/leftovers` | directories in the hub's folder directory that no folder uses, with their size | R |
| `DELETE /api/leftovers/{name}` | delete one, with everything in it | |
| `POST /api/shares` | apply a draft as one revision; `400` for a shared directory or a path without `~` or root (`share_paths.rs`) | M |
| `PATCH`/`DELETE /api/devices/{id}` | rename, block, unblock, remove a device | |
| `GET /api/devices/{id}/browse?path=` | the folder picker: a directory on a device that is online, asked of its agent (409 offline or without an agent, 504 no answer) | R |
| `GET /api/devices/{id}/search?q=&path=` | directories on a device that is online whose name matches `q`, below `path` (empty: the home directory); asked of its agent like `browse` | R |
| `POST /api/enrollments`, `POST /api/enrollments/status` | new pairing code, has a device used it yet | |
| `POST /api/waiting/{fingerprint}/approve`, `…/reject` | decide on a device waiting in the LAN | |
| `POST /api/phones` | add a phone by `syncthingId` (optional `name`), checked by the hub | |
| `DELETE /api/phones/pending/{syncthingId}` | forget a phone's knock at the hub | |
| `GET /api/folders/{id}/conflicts/content`, `POST …/conflicts/resolve` | both sides of a conflict, resolve it | |
| `GET /api/folders/{id}/versions`, `POST …/versions/restore` | versions, gone files marked `deleted`; restore several: `{ "versions": [{ "path", "versionTime" }] }` | |
| `GET /api/folders/{id}/versions/content?path=&versionTime=`, `GET …/versions/file?path=&versionTime=` | a version and the current file as UTF-8 up to 256 KB; the version as `attachment` | |
| `GET /api/folders/{id}/devices/{device}/why?limit=` | per file why it is not in sync, both versions, the newer one, conflict copies ([details](architecture-sync.md#why-not-100)) | R |
| `POST /api/folders/{id}/devices/{device}/revert` | the device gives up its own changes in a folder it only receives | |
| `GET /api/folders/{id}/proton-prefixes` | Proton prefixes in the folder on the hub, for the ignore template ([ignore templates](folders.md#ignore-patterns)) | R |
| `GET /api/events` | activity log | R |
| `GET /api/status` | live status of devices and hub | R |
| `GET /api/ws` | WebSocket: an `update` per change; with `?patch=1` later ones are a `patch` (below) | |
| `GET`/`POST /api/tokens`, `DELETE /api/tokens/{id}` | list, create (token shown once), revoke API tokens | |
| `POST /mcp` | the MCP server (see below) | R/M |

**Live patches:** a `patch` has a JSON merge patch (RFC 7386) as `status`; without `?patch=1` every message is a full `update`. `alive` comes after 20 s of silence.

Every change bumps the revision and sends agents and hub their new state. A failed hub sync is retried after 1 second, doubling up to a minute, until it works or a new revision arrives.

## Desired states { #soll-zustande }

`desired.rs` turns the configuration into one state per device and one for the hub, as pure functions. The topology is a star:

- **Device:** the hub is its only peer; each folder is shared with it.
- **Hub:** every approved device is a peer; each folder is shared with every device that has it. Folders live under `<data>/folders/<Syncthing folder ID>` in mode Both, with staggered versioning (one year by default).
- **Delays:** Syncthing reads changes in after 2 seconds (its default is 10), at the latest after 60 (`engine/src/syncthing_config.rs`).
- **Blocked device:** no desired state; gone from the hub's peers and folders.
- **Phone:** only the hub's side: a peer in the folders it has.
- **Duplicate IDs:** one Syncthing ID is one peer; the store rejects a new duplicate. Old duplicates in two spellings are merged, and the activity log says so.
- **Invalid ID:** left out on the hub, so Syncthing doesn't refuse shared folders (`engine/src/device_id.rs`).

## Devices without an agent { #ohne-agent }

Android phones use [Syncthing-Fork](https://github.com/researchxxl/syncthing-android), so Stellwerk steers only the hub's side (`phones.rs`, `api/phones.rs`, `engine/src/peers.rs`):

1. The phone gets the hub's ID from a QR code (the app's scanner fills in the ID only, `DeviceActivity.java`) and the address typed in.
2. It dials the hub, which lists it in `/rest/cluster/pending/devices`; the monitor shows it as `pending`.
3. `POST /api/phones` checks the ID with `/rest/svc/deviceid` (lib/protocol/deviceid.go) and stores `managed = 0`.
4. A share adds it to the hub's folder, and Syncthing invites the phone.

**Invitation state:** `/rest/db/completion` gives `offered`, `accepted` or `unknown`. `notSharing` is an open invitation, `valid` accepted; a disconnected phone that sent an index (`sequence` > 0) counts as accepted (lib/model/model.go).

A phone connected while the folder was shared sends no new cluster config until it accepts, so `unknown` then means open too.

- **Online and last seen** come from the hub's connection.
- **Agent features** (picker, search, revert, update) answer `409`.
- **Mode:** type and path are set in the app; no hub setting forces send or receive only, so the hub stays Both.
- **Removing** drops the peer; the phone keeps knocking until the server is removed in the app.

## MCP server { #mcp-server }

`crates/zentrale/src/mcp` answers the [Model Context Protocol](https://modelcontextprotocol.io/specification) at `POST /mcp`. Streamable HTTP at its simplest: one JSON-RPC message per POST, a JSON response (`202` for a notification), no sessions or Server-Sent Events, so `GET` and `DELETE` are `405`.

| Protocol | How |
|---|---|
| **2026-07-28** | no handshake; version and capabilities in `params._meta`; answers `server/discover`, `tools/list`, `tools/call`; unknown method `404` |
| **2025-11-25 to 2024-11-05** | `initialize`, `ping`, `tools/list`, `tools/call`; every answer `200` |

- **Modern headers:** `MCP-Protocol-Version`, `Mcp-Method` and, for `tools/call`, `Mcp-Name` must match the body, else `400`, `-32020`, so a proxy routing by header can't be fooled.
- **Unknown version:** `400`, `-32022`, with the supported ones. Results carry `resultType`, server identity and, for lists, cache time.
- **Which era:** modern if `_meta` names a version, or the header names one older clients don't send.
- **Access:** API tokens only, else `401` with `WWW-Authenticate: Bearer`; `tools/list` shows the scope's tools. A foreign `Origin` is rejected.

| Module | Does |
|---|---|
| `rpc` | JSON-RPC messages, errors, version negotiation, the answer to `initialize` |
| `modern` | protocol 2026-07-28: telling it apart, checking `_meta` and headers, `server/discover`, `resultType` and caching hints |
| `tools` | the tools with their annotations (`readOnlyHint`, `destructiveHint`) and what each calls on the server |
| `schemas` | the JSON schemas of the tools' arguments |
| `activity` | the activity feed for `list_activity`, with device and folder names |
| `views` | pure functions: devices and folders by ID or name, and a draft, checked against the configuration, with the paths it gets (the store's default for a new share) |
| `describe` | the draft in sentences, with the folder's size and how long the server keeps its versions |

`preview_shares` and `apply_shares` take the same draft: folder, device, mode (`sendReceive`, `sendOnly`, `receiveOnly`, `off`), optional path. Preview changes nothing; apply uses the same store function as `POST /api/shares`, `update_folder` that of `PATCH /api/folders/{id}`.

The instructions of `initialize` and `server/discover` give the order: find, create, preview, ask, apply; and where to look when something doesn't sync.

## Web UI { #weboberflache }

`web/` is React with TanStack Router, Query and Table, Tailwind 4 with light and dark tokens, Radix-based shadcn-style components and lucide icons. The [User guide](user-guide.md) describes the pages.

- **Redact:** the build swaps React's runtime for [TanStack Redact](https://github.com/TanStack/redact) (a Vite plugin), about a third less initial JavaScript. Vitest stays on React; E2E uses Redact.
- **Embedding:** the release build of the server embeds `web/dist`; paths outside `/api` fall back to `index.html`. Text files are gzipped, API answers not.
- **Texts:** German and English with Paraglide (`web/messages/{de,en}.json`).
- **Theme:** tokens in `src/styles.css` are `light-dark()` pairs; the sidebar's switch (`src/lib/theme.ts`) sets `data-theme` on `<html>`, remembered in local storage.
- **Live:** `/api/ws`; polling every 30 s is only the fallback. After 50 silent seconds the UI reconnects; when the browser is back online or the tab shown, at once if the link is down or quiet for 25 s.
- **Checks:** every response is validated with Zod (`src/api/types.ts`).
- **Demo:** `bun run dev:demo` uses fixtures (`src/demo/`), as do Playwright and screenshots. What the demo can't show is tested in `e2e/tests/server/` with the real build.
