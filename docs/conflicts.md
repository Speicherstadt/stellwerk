---
title: "Syncthing conflicts and files not in sync"
description: >-
  Resolve Syncthing conflict copies side by side, and find out which files keep a device below 100 %,
  why, and what you can do about each one.
---

# Conflicts and files not in sync

Two problems, two places: **a percentage below 100** shows which files lag behind; **Conflicts** shows files changed on two devices.

## Why is a device not at 100 %? { #why-not-100 }

Click the percentage or **own** in the matrix, **View files** on the folder page or **Show** under **Needs you**. The page lists this folder's files that are not in sync on that device.

The numbers at the top count them; the tree shows where they are, with a sign in the column of the side it concerns. An empty cell means nothing is wrong on that side.

| Sign | Meaning |
|---|---|
| ≠ different | the device, which only receives, changed the file itself |
| ↓ still to come | the file or its deletion is on its way. Nothing to do, unless the device only sends here: then it takes nothing over |
| ✕ missing | under the device: deleted there or excluded; under **Server**: only the device has it |
| ⚠ error | the device could not write it, e.g. no permission or space; fix that there, then it carries on |
| ⧉ conflict copy | two devices changed it at the same time ([Conflicts](#conflicts)) |

“Excluded” means an ignore pattern or a [program on the device](reference.md#exclusions-from-other-programs). A directory shows its worst sign and the number of files. Directories with only files still to come start folded. The page lists up to 5,000 files.

**Click a file** to see what is wrong and **what you can do**, then both versions (date, size, who changed it), the newer one, and Syncthing's error message. A failed file is retried by itself within about an hour.

??? note "The device is offline or its agent is old"

    A line at the top says so, and you see only the server's view: the device's own changes then show as ↓, and the line says how many it last reported. A file's reason appears once the device answers.

## A device that only receives changed a file { #receive-only-changes }

Such changes are neither passed on nor overwritten; the matrix shows **own** until you decide. Both buttons under the file need the device online with a current agent.

!!! warning "Both buttons act on all of the device's own changes in the folder"

    They say how many files that is and ask before anything happens.

- **Use the device's version everywhere** sets the device to **Both**. Its changes and deletions go to every device, now and from then on. Where versions differ, the newer wins and the other stays as a conflict copy.
- **Get the server's version** replaces the device's own changes and removes files only the device has.

Before replacing, Stellwerk copies each changed or added file into `.stversions` inside the folder on the device (`name~YYYYMMDD-HHMMSS.ext`, UTC). If a changed file cannot be copied, nothing is replaced and an error names it.

After “everywhere” you can set the device back to Receive only.

## Resolve conflicts { #conflicts }

![A conflict with both versions side by side and a line-by-line diff](screenshot-conflict.png)

A conflict happens when two devices change a file before one has seen the other's change. Syncthing keeps both: the winner keeps the name, the other becomes a *conflict copy* (`config.sync-conflict-20261012-103112-WORKBEN.ts`).

Stellwerk lists the copies it finds on the server, grouped by folder, side by side.

| Choice | Result |
|---|---|
| **Keep this version** (left, current) | the copy is removed; it goes into the versions |
| **Keep this version** (right, the copy) | the copy gets the file's name; the current file goes into the versions |
| **Keep both** | the copy is renamed next to the file to `name.<device>.ext`, e.g. `config.workbench.ts` |

- **Diff:** text files up to 256 KB and 2,000 lines get a line-by-line diff. If the current file was deleted, the copy is shown in full.
- **Resolve all** (several conflicts in a folder): the newer version of each, both, the current or the other one. It asks first.
- **Deleted meanwhile:** it comes back with the newer version; choosing the current version leaves the conflict open.

## Get a discarded version back { #discarded-versions }

The change happens on the server and syncs to every device. You can restore a discarded side in the [**Versions** tab](folders.md#versions) until the maximum age in the folder's settings, even where other versions are thinned out. The same goes for a file you replaced by restoring an older version.

If the folder keeps no versions, the discarded side stays in `.stversions` on the server, as the text under the conflict says.
