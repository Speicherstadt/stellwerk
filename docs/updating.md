---
title: "Update the server and agents, or go back"
description: >-
  Update the Stellwerk server and every agent, know what happens when a new version does not
  start, and go back to an older version.
---

# Update Stellwerk

Update the server with a new image, and the agents from the UI.

!!! warning "Make a backup before you update"

    See [Back up and restore](backup.md#sichern-und-wiederherstellen).

Jump to: [Server](#updating) · [Agents](#update-agents) · [It doesn't start](#rollback) · [Go back](#going-back)

## Update the server { #updating }

!!! warning "From v0.5.0 or older: the hub may listen on all addresses again"

    Up to v0.5.0, `--hub-listen` (`STELLWERK_HUB_LISTEN`) only counted on the first start. Now it counts on every start and replaces an address or port set by hand in `hub/config.xml`; the log warns. Set the option to your value before updating, e.g. if you limited the hub to a VPN address.

1. Make a [backup](backup.md#sichern-und-wiederherstellen).
2. Pull the new image and recreate the container: `docker compose pull && docker compose up -d`, or `podman auto-update`.
3. **Agents up to v0.1.1:** now [update them by hand](#update-by-hand); the new server rejects their sign-in.

The database is migrated on start; before that the server copies it to `stellwerk.db.schema-<number>` next to it. The agents reconnect within 30 seconds.

To decide yourself when new features arrive, use the tag of a minor version, such as `tristanteu/stellwerk:0.6`, instead of `latest`.

**Syncthing:** every Stellwerk version pins one Syncthing version with its checksums. It is updated only with Stellwerk; Syncthing's own auto-upgrade is off.

## Update the agents { #update-agents }

!!! warning "Windows with v0.5.0 or older: update one device first"

    The old task may not start the agent again, and until it does, nothing syncs there. Wait until that device is back before **Update all**. If it stays offline, sign out and in again, or run the installer; the new agent renews the task itself.

**Devices** shows “Update available” next to an agent older than the server. **Update** replaces it; **Update all** does so for every online agent that can.

The agent downloads the server's version from the GitHub release, so the device needs access to github.com. It checks it against `SHA256SUMS` and that it runs, replaces itself, and the service restarts it. The agent must run as a service. If the check or the new program fails, nothing is replaced and the old agent keeps running.

??? note "How Windows replaces a running program"

    The agent takes the release's zip with both programs. The running files move aside as `stellwerk-agent.old.exe` and `stellwerk-agent-background.old.exe`, the new ones take their place and the agent exits. The task starts it again within a minute. **Settings → Apps** keeps showing the installer's version.

## If the new agent doesn't run { #rollback }

The previous version comes back by itself after five failed starts in a row. **Devices** then shows the old version and “Update available”, the agent's log the reason.

- Until the server has accepted the new agent, the old program stays next to it (`stellwerk-agent.previous`, on Windows the `.old.exe` files).
- A server that can't be reached doesn't count as a failure.
- **Newer Syncthing:** the old version can't come back, as its Syncthing can't read the newer data. Install a later, repaired version by the command below.
- Updating from v0.5.0 or older keeps no old program yet.

**Go back by hand** after the server has accepted the new agent: stop it with `service uninstall`, put the older release's program in place and run `service install`. This works only between versions with the same Syncthing; the device's page under **Devices** shows its version.

## Update old agents by hand { #update-by-hand }

Agents before v0.1.12, and on Windows before v0.1.17, can't update themselves. **Devices** shows a command to copy: the server's install script with only the address. It replaces the agent and keeps the pairing.

```sh
curl -fsSL https://github.com/Speicherstadt/stellwerk/releases/download/vX.Y.Z/install.sh | sh -s -- https://sync.example.org
```

On Windows the same in PowerShell with `install.ps1`. After this one time the button does it.

??? note "Linux and macOS without access to github.com"

    Put the new binary in place with `install -m 755 <file> ~/.local/bin/stellwerk-agent`, on macOS also `xattr -d com.apple.quarantine ~/.local/bin/stellwerk-agent`, as `install.sh` does. Then `stellwerk-agent service install` restarts it.

Adjacent agent and server versions work together, except agents up to v0.1.1: they sign in the older way (only via the nonce). The device list shows each version.

## Going back to an older server { #going-back }

A version that migrated the database leaves it in a form older versions refuse to open: they stop with `the database was last used by a newer Stellwerk`. To go back, use the copy from before the migration.

!!! warning "You lose changes made since the update"

    What you changed in Stellwerk since then is lost; the synced files are not affected. That includes [passwords, tokens and blocked devices](backup.md#old-access).

1. Stop the server.
2. Make sure that **every** drive for the hub's folders is mounted.
3. Empty `hub/` except `cert.pem` and `key.pem`, also if the older version starts without that message. With Docker Compose:

    ```bash
    docker compose stop stellwerk
    docker run --rm -v stellwerk_stellwerk:/data alpine sh -c '
      test -f /data/hub/cert.pem && test -f /data/hub/key.pem &&
      find /data/hub -mindepth 1 -maxdepth 1 ! -name cert.pem ! -name key.pem -exec rm -rf {} +'
    ```

4. Enter the older version as the image's tag, such as `tristanteu/stellwerk:0.6.1`, and start it: `docker compose up -d`.
5. Find out which copy belongs to your version: `docker compose logs stellwerk`.
    - **The server runs:** you are done.
    - **It says `last used by a newer Stellwerk` and names a file:** that file is your copy, such as `/data/stellwerk.db.schema-<number>`.
    - **It says `migration … was previously applied but is missing`** (v0.5.0 and older): no file is named. The copy for v0.5.0 is `stellwerk.db.schema-6`, for v0.3.0 and v0.4.0 `stellwerk.db.schema-5`.
    - **It says `newer Stellwerk` without a file, or your copy is not there:** there is none. Start the newer version again, or [restore a backup](backup.md#restore) made with the older one.
6. Put that copy in place of the database.

    !!! warning "Replace `NUMBER` with your copy's number"

        Another number brings back an older database, and you lose everything changed since that copy. Left as it is, the command replaces nothing and says so.

    ```bash
    docker compose stop stellwerk
    docker run --rm -v stellwerk_stellwerk:/data alpine sh -c '
      cd /data && copy=stellwerk.db.schema-NUMBER &&
      { test -f "$copy" || { echo "no $copy: nothing replaced"; exit 1; }; } &&
      cp "$copy" stellwerk.db.new && chown 65532:65532 stellwerk.db.new &&
      rm -f stellwerk.db-wal stellwerk.db-shm && mv stellwerk.db.new stellwerk.db' &&
    docker compose up -d
    ```

Agents don't go back by themselves. Delete the copies once you no longer need them.

??? note "Why the hub folder must be emptied"

    An older version may ship an older Syncthing, which would run on the newer one's index without noticing that it doesn't fit. The hub rebuilds everything else.
