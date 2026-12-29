---
title: "Folders, versions and ignore patterns"
description: >-
  Create synced folders, restore older versions, keep files out with ignore patterns and remove a
  folder without losing the copy on your server.
---

# Folders

Under **Folders** you create folders, restore older versions and decide what is not synced.

Jump to: [Restore a file](#versions) · [Ignore files](#ignore-patterns) · [Remove a folder](#remove-folder)

The list shows each folder's size, state and number of devices. From eight folders on, it has the matrix's search and filter.

## Create a folder { #ordner }

1. Click **New folder**.
2. To put it on a device too, choose a **device** and its folder with the folder button, or type the path. It gets mode Both, and the name follows the chosen folder unless you typed one first. Or keep **Only on the server for now** and share it later in the [matrix](user-guide.md#the-matrix) or when pairing a device.
3. Under **Do not sync**, check [templates](#ignore-patterns) for files that should stay where they are from the start.
4. Click **Create**. The folder is on the server right away.

## Picking a folder on a device { #picking-a-folder-on-a-device }

The folder button next to a path opens the device's folders, starting where the folder is now, otherwise in the home directory.

- Move with **Up one level**, **Home folder**, the drives on Windows, or type a path and press Enter.
- **Own subfolder** puts the folder into a subfolder with its name, such as `Games/Hades` when you pick `Games`; the full path is shown below. Uncheck it if the directory itself holds the files. It starts unchecked at a path you already set under another name, and is missing where the directory already has the folder's name. For a new folder it appears once you have typed a name; otherwise the directory is taken as it is and gives the folder its name.
- **Choose this folder** takes the one shown, or its subfolder if **Own subfolder** is checked. Only folder names leave the device, never files.

The button is disabled while the device is offline. An agent older than v0.1.6 does not answer; type the path instead.

## Folder page: mode and path per device { #folder-page }

![A folder page with mode and local path for each device](screenshot-folder.png)

The **Devices** tab has one row per device. Changes are a draft, as in the matrix: **Save** applies them as one revision, **Discard** forgets them.

- **Mode:** the same choice as in the [matrix](user-guide.md#the-matrix).
- **Local path:** where the folder lives on this device, typed or picked. `~` is the user's home directory, on Windows too.
- **Status:** in sync, syncing with progress, being set up, error, unknown, or how much waits for an offline device (*Offline · deletions pending* if only deletions are left). **View files** opens the [files that are not in sync](conflicts.md#why-not-100).

**A new path** sets the folder up again: Syncthing scans the new place, keeps files already there and fetches the rest. Files at the old path stay; Stellwerk never moves or deletes them.

The **Server** row shows the hub's copy with versions, or what is wrong with it: an error, or how many files it lacks.

## Restore older versions { #versions }

The **Versions** tab shows every file the hub has older versions of, as a tree. When a device changes or deletes a file, the hub keeps the previous version. The line above the tree says how long, and how old the oldest is.

1. **Find the file:** search by path, or tick **Deleted only**. A deleted file is crossed out and marked *deleted*.
2. **Look at it:** click the file, then **View**. Text shows next to the current file with changed lines marked; **Download** saves it.
3. **Restore:** **Restore** next to the version, or **Restore this version** in the view. The devices get the file with the next sync.

A restore can be undone: the file it replaces becomes a version itself.

!!! warning "Restoring several files: ticked files that still exist go back too"

    They return to their previous version; the dialog counts both and lists the files. To restore only deleted files, tick **Deleted only** first.

**Several files:** tick files or whole directories and click **Restore newest versions**. It gives each ticked file its newest version back. A deleted directory comes back in one step.

Changing the search or the filter clears the selection, so nothing hidden is restored. Open conflicts of the folder are on the **Conflicts** tab ([Conflicts](conflicts.md#conflicts)).

## Folder settings { #settings-rename-ignore-patterns-remove }

### Rename a folder { #rename-folder }

**Rename** changes the label everywhere. Paths and the Syncthing ID stay. A name has at most 100 characters, and no two folders share one, ignoring upper and lower case.

### Keep files out with ignore patterns { #ignore-patterns }

**Ignore** takes one pattern per line, the same on every device and the server, in Syncthing's syntax ([Ignoring Files](https://docs.syncthing.net/users/ignoring.html)):

```
node_modules/
target/
*.log
.DS_Store
```

Ignored files are not deleted where they are; they are just no longer synced.

!!! warning "Exception: patterns starting with `(?d)`"

    As in the template **System files**: when their directory is deleted on another device, Syncthing deletes them with it, even if other ignored files keep the directory.

**Templates** above the patterns add ready-made lines. They only fill the field; **Save patterns** applies it.

| Template | Ignores |
|---|---|
| **Game (Proton)** | Proton prefixes, **save games in them included**; [Spielstand](https://github.com/firsttris/spielstand) transfers those |
| **System files** | such as `.DS_Store`, `Thumbs.db` and trash folders |
| **Development** | such as `node_modules` and `target` |
| **Temporary files** | lock files of Word and LibreOffice, `*.tmp`, unfinished downloads |

The last three apply in every subfolder. Exceptions of your own (`!…`) stay in front of them and win.

??? note "Someone else changed the patterns while you were editing"

    The page says what they added and removed. Load their patterns or keep your text, then save.

??? note "Game (Proton): why prefixes and save games are left out"

    A prefix holds settings, drivers and shader cache of the device that created it, so a PC's resolution would end up on a Steam Deck. The template names the prefixes the server finds (`drive_c/` and `system.reg`) and offers each new one.

    If it finds none, it ignores every subfolder called `prefix` or `pfx`. The save games are ignored too: [Spielstand](https://github.com/firsttris/spielstand) transfers those, and two programs writing one file would only make conflicts.

Exclusions that other programs on a device ask for, such as Spielstand's save games, don't show up here ([Reference](reference.md#exclusions-from-other-programs)).

### How long the server keeps versions { #keep-versions }

**Versions on the server** offers off, 30 or 90 days, one or three years. A new folder keeps one year. They are staggered, so older times keep fewer versions.

!!! warning "Shorter or Off"

    Keeping them shorter asks first, because Syncthing deletes the older ones at its next cleanup. **Off** asks too: new changes are no longer kept. The existing versions stay on the server but are no longer listed.

### Remove a folder { #remove-folder }

**Remove folder** stops syncing everywhere and removes it from the server's configuration. The files on the devices stay. A dialog asks about the server's copy:

- **Default:** it stays, with its versions, under [Leftovers on the server](#leftovers), so a folder removed by mistake can still be fetched.
- **Also delete the copy on the server with all versions:** deletes it once the server's Syncthing has let go of the folder.

If that takes over 30 seconds, the folder is removed all the same, the copy stays under Leftovers, and a message says so.

## Leftovers on the server { #leftovers }

A directory on the server that no folder uses, usually the copy of a removed folder, is listed by its folder ID under **Leftovers on the server**, with its size including versions. The card only appears when there is one.

!!! warning "Delete cannot be undone"

    **Delete** (the bin) removes the directory with everything in it, after asking. Stellwerk never deletes one on its own.

The ID is the directory name under `folders/` in the server's data directory.
