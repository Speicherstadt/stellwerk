---
title: "Back up, restore and move the server"
description: >-
  Back up the database and hub identity with one command, restore them into an empty directory and
  move the server without overwriting files on your devices.
---

# Back up and restore

`stellwerk backup` saves the database and the hub's identity. The current files are on your devices and are not in the backup; old versions exist only on the server.

Jump to: [Make a backup](#make-backup) · [Restore](#restore) · [Move the server](#moving)

!!! danger "Never put back the old files of `folders/` or the old index"

    The hub takes old files for new ones. They can then **replace newer files on the devices**, without a conflict copy. An old index can make the hub delete files on the devices or withhold changes. See [If you copied the whole data directory](#whole-copy).

## What is in the data directory { #sichern-und-wiederherstellen }

Everything the server knows is there (`/data` in the container):

| Path | Contains | Back up |
|---|---|---|
| `stellwerk.db` | devices, folders, shares, sessions, activity (SQLite) | **yes**, with `stellwerk backup` |
| `hub/cert.pem`, `hub/key.pem` | the hub Syncthing's identity | **yes**, with `stellwerk backup` |
| the rest of `hub/` | the hub's configuration and index | **no, never**: both are rebuilt; an old index can cause data loss |
| `folders/` | the hub's copy of every folder, with `.stversions` | only `.stversions`, if you need old versions; devices have the current files |
| `syncthing-bin/` | the downloaded Syncthing | no |

## Make a backup { #make-backup }

`stellwerk backup <directory>` writes the database and identity into a new directory, also while the server runs.

!!! warning "The backup holds secrets"

    It contains the hub's private key and the hashes of the password and tokens. Only its owner can read it; keep it that way where you store it. An existing directory is never overwritten.

=== "Docker Compose"

    ```bash
    name=stellwerk-$(date +%F-%H%M)
    docker compose exec -T stellwerk stellwerk backup /tmp/$name
    docker compose cp stellwerk:/tmp/$name .
    ```

    The copy in the container's `/tmp` goes away when the container is recreated.

=== "Podman Quadlet"

    ```bash
    name=stellwerk-$(date +%F-%H%M)
    podman exec systemd-stellwerk stellwerk backup /tmp/$name
    podman cp systemd-stellwerk:/tmp/$name .
    ```

=== "Binary"

    ```bash
    sudo -u stellwerk stellwerk --data-dir /srv/stellwerk backup /srv/stellwerk/backup-$(date +%F-%H%M)
    ```

## Keep the old versions too { #backup-versions }

Only the server has them. Back up the `.stversions` directories, also while the server runs:

```bash
docker run --rm -v stellwerk_stellwerk:/data:ro -v "$PWD":/backup debian:stable-slim \
  sh -c 'cd /data && tar czf /backup/stellwerk-versions.tgz folders/*/.stversions'
```

## Restore { #restore }

!!! warning "Old access counts again"

    Passwords, API tokens and blocked or removed devices come back as in the backup ([what to do](#old-access)).

Put the backup into an **empty** data directory before the first start, owned by the server's user (UID 65532 in the container). With Docker Compose:

1. Create the empty volume and copy the backup in:

    ```bash
    docker compose create stellwerk     # creates the empty volume
    docker run --rm -v stellwerk_stellwerk:/data -v "$PWD/stellwerk-2027-01-31-0400":/backup:ro alpine \
      sh -c 'test -z "$(ls -A /data)" && cp -a /backup/. /data/ && chown -R 65532:65532 /data'
    ```

    If this does nothing and fails, the volume isn't empty: it still holds an earlier server.

2. If you backed up the old versions, unpack them now; they appear in the folders' **Versions** tab again:

    ```bash
    docker run --rm -v stellwerk_stellwerk:/data -v "$PWD":/backup:ro debian:stable-slim \
      sh -c 'tar xzf /backup/stellwerk-versions.tgz -C /data && chown -R 65532:65532 /data'
    ```

3. Start the server: `docker compose up -d`.

The hub then fetches the files from the devices. Devices paired after the backup have to be paired again.

## After a restore { #old-access }

The admin password, API tokens and blocked or removed devices are as they were in the backup. If you changed one since, for example because a token leaked:

1. [Set a new password](installation.md#das-admin-passwort-zurucksetzen), which also revokes every token.
2. Block or remove those devices again.

??? note "The hub's identity was missing"

    The hub gets a new device ID. The server passes it to every agent with the next desired state, so they follow without pairing again. Android phones have no agent and keep the old ID: remove them in the UI and [add them again](android.md#android-phone).

## If you copied the whole data directory { #whole-copy }

This applies to a copy made while the server was stopped, or a backup made as this page described up to v0.5.0. Take only these parts from it:

- `stellwerk.db`, with `stellwerk.db-wal` if it is there
- `hub/cert.pem` and `hub/key.pem`
- the `.stversions` directories in `folders/`

!!! danger "Never put back the old index or the old files, not even together"

    The old index is the rest of `hub/`. Devices that are switched off at that moment could miss later changes for good.

The one exception for the files is a folder whose files no device has any more. Check that first, also on devices that are switched off.

## Move to another server { #moving }

1. Make a backup, then stop the old server for good.
2. [Restore](#restore) on the new one and point the DNS name at it.

!!! warning "Never run two servers with the same hub identity"

    That is why the old server is stopped for good.

- **New hub address:** set the new `STELLWERK_HUB_ADDRESS`; the agents get it with their next desired state.
- **New web address:** the agents keep the old one from `agent.json`. Pair them again, or change `server` there and restart the agent.
