---
title: "User guide: overview and folder matrix"
description: >-
  Share Syncthing folders with devices in one matrix, see at a glance what needs you and read the
  activity log. The first page of the Stellwerk user guide.
---

# User guide: overview and matrix

The overview is where you decide which device gets which folder, and where you see what needs you.

Jump to: [Share a folder](#the-matrix) · [What do the cells mean?](#cell-states) · [Needs you](#braucht-aufmerksamkeit) · [Pair a device](devices.md#pair-device)

## Terms { #begriffe }

| Term | Meaning |
|---|---|
| **Folder** | a set of files that Stellwerk syncs, such as `Documents`; a Syncthing folder with a fixed ID, possibly under a different path on each device |
| **Device** | a computer running the agent, paired with the server; the server machine itself is not one |
| **Hub** | the Syncthing on the server, the **Server** column in the overview |
| **Share** | whether a folder is on a device, and how: a **mode** and a **local path** |
| **Revision** | a number that every change raises by one: a share, a path, a new folder, a blocked device |

| Mode | On the device | Syncthing folder type |
|---|---|---|
| **Both** | changes go out and come in | Send & Receive |
| **Send only** | changes on the device go out; changes from elsewhere are not taken over there | Send Only |
| **Receive only** | changes from elsewhere come in; local changes stay local and are not sent | Receive Only |
| **Off** | the folder is not on the device | – |

??? note "How a change reaches the devices: hub, revision, desired state"

    - **Hub:** it is in every folder, always in mode Both, and keeps old versions of changed and deleted files. That is one year unless the folder's [settings](folders.md#settings-rename-ignore-patterns-remove) say otherwise.
    - **Devices sync only with the hub**, never with each other. A device that was off for a week gets everything when it is back, even if the sender is off by then.
    - **Desired state:** from the revision, the server works out each device's folders, modes, paths and the hub as peer. The agent brings its Syncthing to that state.
    - **Offline devices** get the latest desired state; nothing is replayed step by step. Each device reports its applied revision, so the UI shows who is still waiting.

## Logging in { #anmelden }

There is one admin account. Set its password on the server with `stellwerk set-password` ([Installation](installation.md)); the login page reminds you if none is set.

- A login lasts 30 days. **Log out** is in the box at the bottom of the sidebar.
- A new password logs out every session. A page whose session expired returns to the login.

## Overview { #overview }

![The overview with the status line and the matrix of folders and devices](screenshot.png)

### The status line { #die-karten-oben }

The line under the heading sums up:

- online devices, the one offline the longest and the number of folders
- how much the hub holds and how much space is free there
- the current revision and how many devices have not applied it yet

### Sharing folders in the matrix { #the-matrix }

The matrix has one row per folder and one column per device, with the **Server** column to their left.

!!! warning "Existing ignore patterns on the device are replaced"

    If the folder on the device already has ignore patterns, for example from using Syncthing before, the server's patterns replace them. What only the old ones left out is synced from then on. So copy them into the folder's [settings](folders.md#settings-rename-ignore-patterns-remove) before you add the folder.

??? note "Where the old ignore patterns are kept"

    **Activity** says where. If the connection dropped at that moment, **Activity** may miss it; the old ones are in `replaced-ignores/` all the same ([data directory](reference.md#agent-data-directory)).

1. **Click a cell** and pick the mode: Both, Send, Receive or Off.
2. **New on a device?** The draft asks **Where does it go on the device?** Pick the folder with the folder button or type a path.
3. **Check the draft** at the bottom of the matrix. It says what each change does, such as “Photos is new on laptop and needs 412 GB there.”
4. **Apply** sends all changes as one new revision. **Discard** forgets them.

**The draft stays** while you look at other pages, reload or log in again. **Log out** and closing the tab forget it, and a change someone else made meanwhile drops out of it.

After **Apply**, the matrix says that the changes are saved and on their way, and how many wait for an offline device. The cells show when they have arrived.

### Where a folder may live { #local-paths }

- **Default:** an empty path field means `~/Stellwerk/<folder name>`. You can change it later on the [folder page](folders.md#folder-page).
- **Start of a path:** `~/` for the home directory, or a root (`/`, on Windows a drive like `D:\`). Anything else is refused.
- **One directory per folder:** a path that another folder uses on that device, or inside or above it, is refused. Otherwise files and deletions would spill over.
- **Same default path:** folders such as “Photos” and “Photos.” need different paths.

### What the cells mean { #cell-states }

| In a cell | Meaning |
|---|---|
| **Stores** | the Server column; the hub holds every folder, so it cannot be switched |
| **waiting** | the device is offline and lacks the current revision; it gets the change and files when back, you do nothing |
| a percentage, e.g. `72 %` | the device is not complete yet; **click it** for the [missing files](conflicts.md#why-not-100) |
| **own** | the device keeps changes of its own that others lack; click it to see them |
| **setting up** | the device is online but has not taken the folder yet; that passes within seconds, else **Activity** says why |

A cell never reads 100 % while anything is missing. **own** stays visible while the device is offline, as it last reported it.

### The badge under a folder name { #folder-badges }

Under each folder name are its size and one badge:

| Badge | Meaning |
|---|---|
| *In sync* | the server and every device are known to have everything, deletions included |
| *Syncing · 72 %* | files are on their way |
| *Error* | also shown when the server itself cannot write files |
| *Own version* | a device that only receives keeps a version of its own |
| *Being set up* | the folder is not ready yet |
| *Server lacks 5 files* | for example because the device that has them is offline |
| *Waiting for 1 device* | a change still has to reach it |
| a number of conflicts | open [conflicts](conflicts.md#conflicts) |
| *State unknown* | right after the server started, or when the state cannot be loaded |

An offline device that lacks nothing does not hold up *In sync*. Under each device name are its operating system and whether it is online, or how long it has been offline.

### Large matrices and phones { #search-and-phone }

- **Order:** folders sort by name, numbers as people count (“Site 2” before “Site 10”). A long matrix scrolls in itself.
- **Search:** from eight folders on, a field finds folders by name. **Only what is not in sync** hides what is in sync and what no device holds.
- **Phone held upright:** one block per folder, with a list of devices to **pick the mode**. **Apply** stays at the bottom while the matrix is in sight.
- **Also on a phone:** devices without the folder are folded under **4 devices without this folder**. **72 % – View files** opens a device's files.

## Needs you { #braucht-aufmerksamkeit }

This card lists only what you have to settle, most important first, each with a button to the place to deal with it. With nothing open, it says **Nothing to do.**

| Row | What it means and what to do |
|---|---|
| **Only … left on the server** | the disk is nearly full (below); once full, no change reaches any device |
| **… was changed on two devices at the same time** | a [conflict](conflicts.md#conflicts) |
| **… is waiting for approval** | a device in the LAN wants to pair without a code ([Waiting devices](devices.md#waiting-devices)) |
| **Error in … on …** | Syncthing could not sync files, or a device could not set up the folder; for usual cases it says [what helps](troubleshooting.md#folder-error) |
| **… could not apply all settings** | the same for a whole device, e.g. its Syncthing does not answer; the button opens it |
| **… notices changes only at the next scan** | Syncthing cannot watch the folder there ([What helps](troubleshooting.md#unwatched)) |
| **… has changes of its own and does not pass them on** | a Receive only device changed or deleted files; **Show** opens [what you can do](conflicts.md#why-not-100) |
| **… never connected** | the device was created, but its agent never signed in |
| **… has agent …, the server …** | agents are older than the server (one row for all); [update](updating.md#updating) them under **Devices** |

**Disk nearly full** means less than a tenth free, on a large disk less than 20 GB. To free space, delete [leftovers](folders.md#leftovers) under **Folders** or keep versions for a shorter time.

A device that is only offline is not listed: its changes wait on the server and are sent when it is back.

??? note "Folding the card and a brand-new server"

    Until you click it, the card is open when something is urgent (a conflict, an error, a server running out of space) and otherwise folded. Once you fold or unfold it, the browser keeps it that way.

    On a new server, **Getting started** shows the way to the first folder: pair a device, choose a folder, bring it to more devices.

## Activity { #aktivitat }

The log shows what happened recently, grouped by day. **Show older** reaches back up to 500 entries.

- **Devices:** paired, gone online and offline
- **Files:** changed or deleted, counted over 30 seconds, e.g. “Laptop changed 18 files in Projects”
- **Restore:** deletions link to the versions on the server, if the folder keeps any
- **Conflicts and versions:** conflicts found and resolved, versions restored
- **Problems:** a server running out of space, errors with their folder and often what helps
- **Configuration:** shares, folders, devices and API tokens, with the token's name if a script or assistant made the change

??? note "Small print of the log"

    Many conflicts in a folder at once are one entry with their number. A configuration change without a token name came from the browser. A time is shown only where it changes.

## Live updates { #live-aktualisierung }

The UI updates within a second; you don't need to reload. The box at the bottom of the sidebar shows the server's state (**Server online** or reconnecting), its address, the revision and the installed version with its release notes.

**New version – reload the page** there means the server was updated and the open page can no longer read it.

## Language, colours and phones { #language-and-theme }

- **Language:** German or English, following the browser; **DE | EN** at the bottom of the sidebar switches it.
- **Colour scheme:** three buttons next to it: like the system, light or dark. The browser remembers both choices.
- **Phone:** the sidebar is behind the menu button at the top left. The login page has the language and colour buttons too.

## Other parts of the user guide { #more }

- <a id="pair-device"></a>**Pair a device** and manage it: [Devices and pairing](devices.md#pair-device).
- <a id="android-phone"></a>**Android phone:** [Adding an Android phone](android.md#android-phone).
- <a id="why-not-100"></a>**Below 100 %?** [Files that are not in sync](conflicts.md#why-not-100).
- <a id="conflicts"></a>**Two versions of a file:** [Conflicts](conflicts.md#conflicts).
- <a id="claude-code-and-other-assistants-mcp"></a>**Claude Code and other assistants:** [API tokens and MCP](assistants.md#claude-code-and-other-assistants-mcp).
- <a id="tray-icon"></a>**Tray icon on Linux:** [On a device](on-a-device.md#tray-icon).
- **Folders, versions and ignore patterns:** [Folders](folders.md#ordner).
