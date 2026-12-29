---
title: "Pair and manage devices"
description: >-
  Pair a computer with one command and a one-time code, or approve it on the LAN, then rename, block
  or remove your devices in Stellwerk.
---

# Devices and pairing

Pair a computer once, then see its state, update its agent or block it from one page. Phones are different: see [Adding an Android phone](android.md#android-phone).

## Pairing a device { #pair-device }

![The pairing dialog with the command for the agent and a one-time code](screenshot-pairing.png)

1. Click **Pair device** (also in the overview) and choose the device's operating system.
2. Copy the command and run it on the device in a terminal, as your normal user. It contains a **one-time code**, valid for 15 minutes and once. On Windows the dialog shows a PowerShell command instead.

    ```bash
    curl -fsSL https://github.com/Speicherstadt/stellwerk/releases/download/vX.Y.Z/install.sh | sh -s -- https://sync.example.org K7Q2-MX9P-41TZ
    ```

3. Wait until the dialog shows the device with its operating system, agent version and fingerprint.
4. Answer **Which folders should it get?** The chosen folders are shared in mode Both.
5. For each folder, pick the place with the folder button, or leave it empty for `~/<folder name>` ([Where a folder may live](user-guide.md#local-paths)).

The command downloads the agent, pairs it and starts it. If the code expires, the dialog offers **Create a new code**.

**Later** closes the dialog; the device is paired anyway and shows up in the list.

- **Windows:** the [installer](agent.md#windows-installer) also asks for the address and code.
- **By hand:** **Install the agent by hand** links to the [manual steps](agent.md#by-hand).

## Pairing without a code on the LAN { #waiting-devices }

In the same network as the server, run `stellwerk-agent join` without `--server` and without a code. It finds the server via mDNS and shows the device's **fingerprint**, such as `9C41-07AB-E2D5-3F18`.

!!! warning "Compare the fingerprint before you approve"

    Anyone in your network can ask to be paired. **Approve** only if the fingerprint in the UI is the one the device showed.

As soon as its agent is running, the device shows up under **Devices → Waiting devices** and under **Needs you**.

- **Reject** turns it away until the server restarts.
- At most 20 devices wait, only in memory. They drop off when their agent stops.

## The device list { #gerate }

![The device list with one card per device](screenshot-devices.png)

There is one card per paired device: those that need you first, then online, then offline ones. The server comes last.

On top is the name and **the state in one word**: *Error in 1 folder*, *1 own version*, *Invitation open*, *Update available*, *Offline for 3 days*, *Syncing · 72 %*, *Being set up*, *State unknown*, *In sync* or *Blocked*. *Invitation open* means a phone has not accepted a folder in its app.

| Line | Says |
|---|---|
| **Now** | what the device is doing (“Receiving 18 changes · 72 %”); a blocked one has **Unblock** here |
| **Folders** | how many it holds; a folder with a problem by name (“PAW Patrol World: own version”), which leads there |
| **Agent** | its version; if an update is due, both versions and **Update** or **Update command** (only while online) |
| **Seen** | when it was last connected |
| **System** | Linux, Windows, macOS or the app on a phone |

The server's card has its **Version** and the **Address** for the devices instead of the last three lines.

- **Open a card** for status, last seen, fingerprint, Syncthing version, the folders with mode, path and progress, and the agent update, with the command for agents that cannot update themselves. Phones without an agent are [marked as such](android.md#android-status).
- **Cards** or **List** at the top right; the list is denser, in the same order. The browser remembers it.
- **Search** by name and filter by online or offline.

## Rename, block or remove a device { #device-actions }

These are in the **⋯** menu of each card, row and device page.

| Action | What it does |
|---|---|
| **Rename** | changes the name only in Stellwerk; the device's hostname stays |
| **Block** | no more folders, the hub stops syncing with it and turns its agent away; files stay; **Unblock** brings everything back |
| **Remove …** | deletes the device from Stellwerk; its folders are no longer synced, its files stay; pair it again to use it |

The hub turns a removed device's Syncthing away from then on. A lost or sold device should be blocked or removed ([Security](security.md#checkliste)).
