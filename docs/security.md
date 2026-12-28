---
title: "Security: trust model and data protection"
description: >-
  Who can read and change what in Stellwerk, how connections and the data directory are protected, how
  updates are checked and what to do before going public.
---

# Security

What protects what in Stellwerk and whom you have to trust: trust model, connections, admin login,
  API tokens, pairing, updates and a checklist.
---

# Security

What protects what in Stellwerk, and whom you have to trust. In short: **Whoever controls the
server decides which folders every device syncs, and where.** Protect the admin password and the
server the way you would protect the devices themselves.

Jump to: [Checklist](#checkliste) · [Login, tokens and pairing](access.md) · [Report a vulnerability](#eine-schwachstelle-melden)

## Trust model { #vertrauensmodell }

| Party | Can |
|---|---|
| **Admin** (the one login) | decide what every device syncs, in which mode and path; read all server files; resolve conflicts and restore |
| **Server** (root on the host, or the container's volume) | read and change every synced file in the hub's copy, the database and the hub's identity |
| **A paired device** | send changes into folders it holds as Both or Send only; they reach server and other devices |
| **Someone on the LAN** | ask to be paired without a code; becomes a device only if the admin approves |
| **Someone on the internet** | reach the login page, agents' sign-in and `/api/health`, if the web port is public |

The admin downloads versions always as an attachment, never shown by the browser itself, and never through a symbolic link a device synced. `/api/health` answers only `200` or `503`.

## A central server can reach device files { #central-control }

**The agent follows the server.** It sets up Syncthing as the desired state says, including a folder's local path, with the rights of its user. It doesn't restrict paths.

So an admin, or an attacker with the password or control of the server, can share a folder with any path the device's user can read or write. They could read files there or put files on it.

That is the point of central management, and why the server is the most valuable part to protect. The agent never deletes files and never runs commands it receives.

## The server holds plaintext { #plaintext }

The hub holds a normal, unencrypted copy of every folder, with
versions. Encrypting folders on the hub (Syncthing's untrusted devices) is not supported yet.

## Connections { #verbindungen }

```text
Browser ──HTTPS (proxy)──▶ Server ◀──WSS (proxy)── Agent
                             │                        │
                     REST, 127.0.0.1           REST, 127.0.0.1
                             ▼                        ▼
                     Hub Syncthing ◀──TLS 1.3──▶ Device Syncthing
```

### Browser and agents to the server { #browser-to-server }

- **One web port** serves the UI, the API and the agents' WebSocket. Stellwerk speaks plain HTTP; TLS comes from the [reverse proxy](installation.md#reverse-proxy-and-tls).
- **Certificates:** agents check the proxy against the system's root certificates, plus a private CA if the server has one (`--ca-cert`).
- **Private CA:** the agent fetched it during pairing without trusting the connection. It kept it only because its SHA-256 matched the pairing command's fingerprint, copied from a trusted UI.
- **`/ca.crt`** needs no login and serves only the first certificate in the file.

!!! warning "Server up to 0.5.0 with a private CA?"

    Those versions served the whole `--ca-cert` file. If yours also held the CA's private key, replace that key.

!!! warning "`http://` means no encryption"

    A server address with `http://` is fine on a trusted LAN, but then nothing is encrypted, not even the pairing code.

### Devices and hub { #devices-to-hub }

- **Syncthing's own protocol:** TLS with each side's certificate; each side accepts only the device IDs (certificate hashes) it was given.
- **No outsiders:** the server gives agents the hub's ID and the hub the IDs of approved devices, so no one else can join a folder, even through the open sync port.
- **No detours:** discovery servers and relays are off; data goes only between a device and the hub.

### Stellwerk and Syncthing { #stellwerk-to-syncthing }

Each Syncthing's GUI/REST API listens on `127.0.0.1` on a random port, with a new random API key on every start. The key reaches Syncthing through the environment, not the command line, where local users could read it (`ps`). Other users on the machine could reach the port, but not without the key.

## The data directory { #data-directory }

- **New data directory:** readable only by the server's user (`700`), as is a new `folders/` inside.
- **Database:** `stellwerk.db`, with password hash and activity log, gets `600` on every start, also in older installations.
- **Existing directory:** it keeps its mode, so other programs that read `folders/` keep working. If nothing needs that, close it: `chmod 700 /srv/stellwerk`.

??? note "Let another program read the hub's copies"

    In a new installation, open the data directory and `folders/` to it (`chmod 755` on both, or a common group). Leave `UMask=0077` out of the [systemd unit](installation.md#zentrale-als-programmdatei), or each new folder is closed to everyone but the server's user. The database stays closed either way.

## On the devices { #auf-den-geraten }

- The agent runs as a normal user, without administrator rights, so it can only reach what that
  user can reach.
- It downloads exactly the Syncthing version pinned in the source code from Syncthing's GitHub releases.
- Before starting it, it checks its **SHA-256** against the checksum compiled into Stellwerk. Syncthing's auto-upgrade is off.
- It never touches another Syncthing on the machine; its own has its own home directory and ports.
- At the server's request it lists subdirectories (the folder picker) or searches directories by name.
- Only names and paths of directories leave the device, never files or their contents.
- A search skips hidden directories, follows no symbolic links and stops after 8 levels, 50 matches or 10 seconds.

## Updates and releases { #updates-und-releases }

GitHub Actions builds release images and agents from the tagged source code, after the full test
suite. Every release lists the agents' SHA-256 sums in `SHA256SUMS`.

An agent only updates itself when the UI asks. The server only names a version: the agent downloads it over HTTPS from the project's GitHub releases and checks it against `SHA256SUMS`.

It installs only a newer `x.y.z`. So a compromised server can ask for a genuine newer release, but can't put its own program on devices or roll back.

!!! warning "There is no signature on top"

    Whoever controls the project's GitHub releases could publish a malicious version, and the agents would trust it.

## Checklist { #checkliste }

- [ ] The web port is reachable from outside only over HTTPS.
- [ ] The admin password is long and isn't used anywhere else.
- [ ] Only the API tokens in use exist, each with the narrowest scope that is enough.
- [ ] `stellwerk backup` runs regularly ([Backup](installation.md#sichern-und-wiederherstellen)), and
      the backup, which holds the hub's private key, is protected as well as the server.
- [ ] Waiting devices are approved only after comparing the fingerprint.
- [ ] A lost or sold device is **blocked** or **removed** in the UI.

## Reporting a vulnerability { #eine-schwachstelle-melden }

How to report one privately and which versions get fixes is in
[`SECURITY.md`](https://github.com/Speicherstadt/stellwerk/blob/main/SECURITY.md).
