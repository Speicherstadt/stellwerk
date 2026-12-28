---
title: "What the agent does on a device"
description: >-
  What the Stellwerk agent changes on your computer, what the Linux tray icon colors mean and how a
  script asks whether everything is in sync.
---

# What happens on a device

The agent runs in the background and sets up its own Syncthing the way the server says.

## What it touches, and what not { #was-auf-einem-gerat-passiert }

- It runs as the user who installed it, without administrator rights ([Running in the background](agent.md#running-in-the-background)).
- It has its **own Syncthing** with its own configuration and ports in its data directory. A Syncthing you already use is not touched.
- That Syncthing talks only to the hub. The device needs no open port; it connects outward to the server.
- On a configuration change it adds, changes or removes folders. It **never deletes files**: a folder set to **Off** is no longer synced, and its files stay.
- The devices keep no versions; the server does that.

## The tray icon on Linux { #tray-icon }

On Linux the agent shows a rounded square with a white folder in the panel's tray. Its color is the state.

| Icon | State |
|---|---|
| green | connected, every folder in sync |
| blue | connected, a folder is syncing or still fetching |
| grey | not connected yet, or the server is unreachable and the agent keeps trying |
| orange | waits for approval on the server; the tooltip shows the fingerprint |
| red | turned away, a folder has an error or failed files, or applying the configuration failed |

An orange or red icon asks the panel for attention; the tooltip says which folder and why. The menu opens the web UI, lists errors and folders, and shows the device name and agent version.

??? note "No icon?"

    - It needs a systemd user service, as `stellwerk-agent service install` sets up, and a panel that shows StatusNotifierItems.
    - KDE Plasma shows them; GNOME needs the AppIndicator extension (on in Ubuntu).
    - With lingering, the icon appears when the panel starts, and again after a panel restart.
    - Without such a panel, or as a system service of your own (no session bus), there is no icon; the agent works anyway.

To leave it out, add `Environment=STELLWERK_TRAY=0` with `systemctl --user edit stellwerk-agent` and restart the service. macOS and Windows have no icon yet; [`stellwerk-agent status`](reference.md#agent) shows the same everywhere.

??? note "Name and language in the menu"

    The menu shows the device name the agent suggests (the hostname), even if you renamed the device in the UI. The texts are German if the session's language is German, otherwise English.

## Ask from a script or an assistant { #scripts-and-assistants-on-a-device }

On the device, `stellwerk-agent status` tells a script or an assistant such as Claude Code whether the agent is connected and each folder in sync, without a token or the server.

`--json` prints it for programs. The exit code says it in one number, `0` for in sync ([fields and codes](reference.md#agent)).
