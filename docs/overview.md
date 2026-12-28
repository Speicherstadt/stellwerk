---
title: "Documentation: set up and run Stellwerk"
description: >-
  Find your way through the Stellwerk docs: install the server, pair devices, share folders, operate
  it safely and see how Syncthing is controlled.
---

# Overview

Stellwerk is a central web UI for Syncthing on your own server: pair a device once, then decide in one place which folders it gets. New here? Start with [Getting started](getting-started.md), or try the <a href="demo/">demo</a> in your browser.

## Set up { #set-up }

<div class="grid cards" markdown>

- :material-rocket:{ .lg .middle } **[Getting started](getting-started.md)**

    ---

    From zero to a first synced folder

- :material-server-outline:{ .lg .middle } **[Install the server](installation.md)**

    ---

    Docker, Podman or binary, HTTPS, firewall

- :material-monitor:{ .lg .middle } **[Install the agent](agent.md)**

    ---

    Linux, macOS, Windows · [Android phone](android.md) · [Hosted](hosted.md)

</div>

## Use { #use }

<div class="grid cards" markdown>

- :material-grid:{ .lg .middle } **[Overview and matrix](user-guide.md)**

    ---

    Who gets which folder, and what needs you

- :material-monitor:{ .lg .middle } **[Devices and pairing](devices.md)**

    ---

    Pair, block, remove · [Tray icon and status](on-a-device.md)

- :material-folder-outline:{ .lg .middle } **[Folders](folders.md)**

    ---

    Restore versions, ignore files, remove folders

- :material-call-split:{ .lg .middle } **[Conflicts and files not in sync](conflicts.md)**

    ---

    Why a device is not at 100 %

- :material-robot-outline:{ .lg .middle } **[API tokens and assistants](assistants.md)**

    ---

    Scripts, Claude Code, MCP

- :material-lifebuoy:{ .lg .middle } **[Troubleshooting](troubleshooting.md)**

    ---

    Pairing, syncing or the server fails; logs

</div>

## Operate { #operate }

<div class="grid cards" markdown>

- :material-update:{ .lg .middle } **[Update](updating.md)**

    ---

    Server and agents, and how to go back

- :material-database-outline:{ .lg .middle } **[Back up and restore](backup.md)**

    ---

    One command; move to another server

- :material-shield-check-outline:{ .lg .middle } **[Security](security.md)**

    ---

    Who can do what · [Login, tokens, pairing](access.md) · [Reference](reference.md)

</div>

## Develop { #develop }

<div class="grid cards" markdown>

- :material-sitemap-outline:{ .lg .middle } **[Architecture](architecture.md)**

    ---

    Parts, protocol, server, sync, agent

- :material-code-tags:{ .lg .middle } **[Development](development.md)**

    ---

    Build, test, release

- :material-source-pull:{ .lg .middle } **[Contributing](mitwirken.md)**

    ---

    Report a bug or send a pull request

</div>

![Stellwerk overview: a matrix of folders and devices with the server's column, live status and a draft of two changes](screenshot.png)

## How it works in one minute { #so-funktioniert-es-in-einer-minute }

```mermaid
flowchart LR
    UI["Web UI<br/>(your browser)"] -- HTTPS --> Z
    subgraph Server
        Z["Stellwerk server<br/>web UI, database,<br/>desired state"] -- REST API --> H["Hub Syncthing<br/>full copy of every folder"]
    end
    subgraph "Every device"
        A["stellwerk-agent"] -- REST API --> S["own Syncthing"]
    end
    A -- "WebSocket (HTTPS)<br/>desired state, status" --> Z
    S -- "Syncthing protocol (TLS)<br/>files" --> H
```

- The **Stellwerk server** stores which folder goes to which device and turns that into a *desired state* per device.
- A small **agent** on every computer brings its own Syncthing and sets it up as the server says. Android phones use [Syncthing-Fork](android.md#android-phone) instead.
- A **hub Syncthing** on the server is in every folder and keeps a full copy with versions. So two PCs that are never on at once still get each other's changes.
- **Syncthing transfers the files,** encrypted and directly between device and server. Stellwerk never touches your files, except when you resolve a conflict or restore a version.

## Status { #stand }

Stellwerk is before v1.0. Server, agent with service and Windows installer, pairing with a code or on the LAN, matrix, live status, conflicts, versions and ignore patterns work. They are tested against real Syncthing on Linux, Windows and macOS.

Every release publishes the image `tristanteu/stellwerk` and the agents on [GitHub](https://github.com/Speicherstadt/stellwerk/releases); the agents update themselves from the UI on all three systems. See the [roadmap](architecture.md#roadmap).
