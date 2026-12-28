---
title: "API tokens and Claude Code (MCP)"
description: >-
  Create scoped API tokens for scripts and connect Claude Code or another MCP client, so an assistant
  can set up syncing and preview it before applying.
---

# API tokens and assistants

Give scripts and AI assistants such as Claude Code access without your password.

## Create an API token { #api-tokens }

1. Open **API tokens** in the sidebar.
2. Give the token a name that says where it is used, pick a scope and click **Create token**.
3. Copy the token (`stw_…`). It is shown only this once.

Only its hash is stored, so a lost token cannot be shown again: revoke it and create a new one. The list shows when each was created and last used. **Revoke** turns it away at once; a new admin password revokes every token.

!!! warning "A Manage token is nearly as powerful as your password"

    It can share a folder with any paired device under any path. Use **Read** where that is enough ([Security](access.md#api-tokens)).

| Scope | May |
|---|---|
| **Read** | the overview, live status, activity, leftovers on the server and folders on a device (the folder picker) |
| **Manage** | also create and rename folders, set ignore patterns and apply shares |

Whatever the scope, these need the login in the browser: removing or blocking devices, pairing, deleting folders or leftovers, conflicts, versions (restoring them and how long they are kept) and the tokens.

Send a token as `Authorization: Bearer stw_…`:

```sh
curl -H "Authorization: Bearer stw_…" https://sync.example.org/api/overview
```

## Connect Claude Code and other assistants (MCP) { #claude-code-and-other-assistants-mcp }

The server is an [MCP](https://modelcontextprotocol.io) server at `/mcp`, so an assistant can set up syncing: “Sync Game of Thrones from the NAS to my laptop.” After you create a token, the page shows the command for Claude Code:

```sh
claude mcp add --transport http --scope user stellwerk https://sync.example.org/mcp \
  --header "Authorization: Bearer stw_…"
```

`claude mcp list` should then show `stellwerk … Connected`. Other MCP clients take the same URL and header (transport “Streamable HTTP”). The server speaks MCP 2026-07-28, which needs no handshake, and 2025-11-25 down to 2024-11-05 for older clients.

## What an assistant can do { #mcp-tools }

| Tool | Does | Scope |
|---|---|---|
| `list_devices` | the paired devices, online or not | Read |
| `list_folders` | folders with size, ignore patterns, conflict copies; per device mode, path, sync state, what is missing, failed files, why stopped | Read |
| `list_activity` | recent events, newest first: devices, files, conflicts, errors, low space, who changed the configuration | Read |
| `browse_device` | subdirectories of a directory on an online device, like the folder picker | Read |
| `search_device` | directories on an online device by name, from the home directory or a path | Read |
| `preview_shares` | checks a draft of modes and paths and describes it with the folder's size; changes nothing | Read |
| `create_folder` | a new folder on the server | Manage |
| `update_folder` | renames a folder or replaces its ignore patterns (“leave out `node_modules`”) | Manage |
| `apply_shares` | applies the draft as one revision, like **Apply** in the matrix | Manage |

`search_device` finds “game of thrones” as `Game.of.Thrones.S01`. An agent older than v0.1.10 does not answer a search, and a device must be online to be searched or browsed.

## Before anything is applied { #mcp-safety }

The assistant is instructed to show you the preview first, including the space the folder needs on the server and each receiving device. Claude Code also asks before every tool that changes something.

Applying only changes the configuration: a folder set to **Off** keeps its files on the device. An assistant sees conflict copies in `list_folders` but cannot resolve them.
