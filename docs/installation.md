---
title: "Install the server with Docker or Podman"
description: >-
  Install the Stellwerk server with Docker, Podman or a single binary, put it behind an HTTPS reverse
  proxy and open the right ports in the firewall.
---

# Installation

Set up the **server** once, then the **agent** on every device. This page is the server for real-world use; [Getting started](getting-started.md) is shorter for a first try.

Next: [Install the agent](agent.md) · [Update](updating.md) · [Back up and restore](backup.md). No server of your own? See [Hosted or through a partner](hosted.md).

Jump to: [Docker Compose](#docker-compose) · [Binary](#zentrale-als-programmdatei) · [HTTPS](#reverse-proxy-and-tls) · [Private CA](#behind-a-private-ca) · [Forgot password](#das-admin-passwort-zurucksetzen)

## What you need { #voraussetzungen }

**Server:** Linux on `amd64` or `arm64` with Docker or Podman, or the single binary. It needs space for a full copy of every folder including versions; by default the hub keeps them for one year.

The devices must reach it on two ports:

| Port | Protocol | Used by | Must be reachable |
|---|---|---|---|
| 8080 (default for `--listen`) | HTTP, WebSocket | web UI, agents' connection to the server | from devices and browser; from outside only through a TLS proxy (443) |
| 22001 (default for `--hub-listen`) | TCP (Syncthing, TLS) | file transfer between devices and hub | from the devices, directly |
| 5353 | UDP multicast (mDNS) | pairing on the LAN without a code | only on the LAN; optional |

The hub uses 22001 instead of Syncthing's usual 22000, so a Syncthing already on the server keeps its port.

**Devices:**

- Linux (`x86_64`, `aarch64`; static builds for any distribution), Windows 10 or 11 (`x86_64`), macOS (Apple Silicon and Intel).
- Outgoing connections to the server on the two ports. **No** open port is needed; the hub never dials them.
- No administrator rights: the agent runs as a normal user.

## Get the image { #image }

Every [release](https://github.com/Speicherstadt/stellwerk/releases) publishes the image `tristanteu/stellwerk` on Docker Hub and `ghcr.io/speicherstadt/stellwerk`, and includes the agents. To build them yourself, see [Development](development.md#building).

??? note "Using an image under `ghcr.io/firsttris/stellwerk`?"

    Releases from before the move to the Speicherstadt organization stay there, and it gets no new versions. Switch to Docker Hub or to the new name.

## Server as a container { #zentrale-als-container }

The image holds the server with the web UI and the pinned Syncthing. It runs as an unprivileged user (UID 65532), keeps everything under `/data` and shuts down cleanly on `SIGTERM`, with the hub Syncthing.

!!! warning "HTTPS before you open it to the outside"

    The admin password, session cookie and device sign-in go over the web port. Set up the [reverse proxy](#reverse-proxy-and-tls) before it is reachable from outside your own network.

### Docker Compose { #docker-compose }

```yaml
services:
  stellwerk:
    image: tristanteu/stellwerk:latest
    restart: unless-stopped
    stop_grace_period: 30s      # time to close the database and the hub cleanly
    ports:
      - "127.0.0.1:8080:8080"   # web UI and agents, only for the TLS proxy on this host
      - "22001:22001"           # the hub's sync port, reachable from the devices
    environment:
      STELLWERK_HUB_ADDRESS: tcp://sync.example.org:22001
      STELLWERK_PUBLIC_URL: https://sync.example.org
    volumes:
      - stellwerk:/data
volumes:
  stellwerk:
```

```bash
docker compose up -d
docker compose exec stellwerk stellwerk set-password
```

It asks for the password twice and hides your typing. From a script, pipe it in instead: `docker compose exec -T stellwerk stellwerk set-password <<< 'a long password'`.

- **Hub address:** `STELLWERK_HUB_ADDRESS` tells devices where the hub is. In a container the hostname is the container's, so always set it. A different outside port goes into the address.
- **Host directory instead of the volume:** it must belong to the container's user: `sudo chown 65532:65532 /srv/stellwerk`.

### Podman Quadlet { #podman-quadlet }

`/etc/containers/systemd/stellwerk.container`:

```ini
[Unit]
Description=Stellwerk server

[Container]
Image=docker.io/tristanteu/stellwerk:latest
PublishPort=127.0.0.1:8080:8080
PublishPort=22001:22001
Environment=STELLWERK_HUB_ADDRESS=tcp://sync.example.org:22001
Environment=STELLWERK_PUBLIC_URL=https://sync.example.org
Volume=stellwerk.volume:/data
AutoUpdate=registry
StopTimeout=30
HealthCmd=["/usr/local/bin/stellwerk", "healthcheck"]
HealthStartPeriod=31m

[Service]
Restart=always

[Install]
WantedBy=multi-user.target
```

`/etc/containers/systemd/stellwerk.volume` contains only `[Volume]`. Then:

```bash
systemctl daemon-reload && systemctl start stellwerk
podman exec -it systemd-stellwerk stellwerk set-password
```

`AutoUpdate=registry` lets `podman auto-update` (or its timer) pull new images.

### Pairing on the LAN from a container { #lan-pairing-from-a-container }

mDNS needs the server in the same network segment as the devices. With port mapping the announcement doesn't leave the container.

- **Use the host network:** `network_mode: host` in Compose, `Network=host` in Quadlet, and leave out the port mappings.
- **Or** pass `--server` to `stellwerk-agent join`; approving a device without a code works the same way.

## Server as a binary { #zentrale-als-programmdatei }

The server is one file, `stellwerk`, with the UI built in. On first start it downloads the pinned Syncthing into its data directory, or uses the one you give with `--syncthing`.

```bash
stellwerk --data-dir /srv/stellwerk set-password      # once; asks for the password
stellwerk --data-dir /srv/stellwerk \
  --listen 127.0.0.1:8080 \
  --hub-listen tcp://0.0.0.0:22001 \
  --hub-address tcp://sync.example.org:22001 \
  --public-url https://sync.example.org
```

### As a systemd service { #systemd }

The service gets its own user, which must own the data directory. So create the user first and set the password as that user (as root):

```bash
useradd --system --home /srv/stellwerk --create-home stellwerk
sudo -u stellwerk stellwerk --data-dir /srv/stellwerk set-password
```

`/etc/systemd/system/stellwerk.service`:

```ini
[Unit]
Description=Stellwerk server
After=network-online.target
Wants=network-online.target

[Service]
User=stellwerk
Environment=STELLWERK_DATA=/srv/stellwerk
Environment=STELLWERK_LISTEN=127.0.0.1:8080
Environment=STELLWERK_HUB_ADDRESS=tcp://sync.example.org:22001
Environment=STELLWERK_PUBLIC_URL=https://sync.example.org
ExecStart=/usr/local/bin/stellwerk
UMask=0077
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
systemctl enable --now stellwerk
```

Every option is in the [Reference](reference.md#zentrale).

## Reverse proxy and TLS { #reverse-proxy-and-tls }

Put the web port behind a reverse proxy with HTTPS before it is reachable from outside your own network. The proxy must:

- pass through WebSockets on `/api/ws` (live updates) and `/api/agent/ws` (agents);
- set `X-Forwarded-Proto: https`, so the server marks the session cookie as `Secure`.

The hub port 22001 does **not** go through the proxy: Syncthing encrypts it itself with TLS and fixed device IDs.

=== "Caddy"

    ```caddy
    sync.example.org {
        reverse_proxy 127.0.0.1:8080
    }
    ```

    Caddy gets the certificate, passes WebSockets through and sets `X-Forwarded-Proto` on its own.

=== "nginx"

    ```nginx
    server {
        listen 443 ssl;
        server_name sync.example.org;
        # ssl_certificate …; ssl_certificate_key …;

        location / {
            proxy_pass http://127.0.0.1:8080;
            proxy_http_version 1.1;
            proxy_set_header Upgrade $http_upgrade;
            proxy_set_header Connection $connection_upgrade;
            proxy_set_header Host $host;
            proxy_set_header X-Forwarded-Proto $scheme;
            proxy_read_timeout 1h;   # the WebSockets stay open
        }
    }
    map $http_upgrade $connection_upgrade { default upgrade; '' close; }
    ```

=== "Traefik (Compose labels)"

    ```yaml
        labels:
          - traefik.enable=true
          - traefik.http.routers.stellwerk.rule=Host(`sync.example.org`)
          - traefik.http.routers.stellwerk.entrypoints=websecure
          - traefik.http.routers.stellwerk.tls.certresolver=letsencrypt
          - traefik.http.services.stellwerk.loadbalancer.server.port=8080
    ```

    Traefik passes WebSockets through and sets `X-Forwarded-Proto` on its own. Leave out the port mapping for `8080` in that case.

Once the proxy is up, pair devices with `--server https://sync.example.org`. The pairing dialog takes the address from the browser, so open the UI through the proxy. A certificate from a private CA needs `--ca-cert` (below).

## Behind a private CA { #behind-a-private-ca }

With a certificate from a private CA, such as Caddy's `tls internal` or step-ca, no device trusts the proxy yet: `curl` and the agent refuse the connection.

1. Give the server the CA's certificate with `--ca-cert` (`STELLWERK_CA_CERT`).
2. Create a new pairing command. It now carries the CA's SHA-256 fingerprint (`--ca-sha256 …`, on Windows `-CaSha256 …`).

The server serves the CA at `/ca.crt`. The agent fetches it, keeps it only if the fingerprint matches, and trusts it alongside the system's root certificates. Nothing is installed by hand on the device.

With Caddy in Docker Compose, give Stellwerk Caddy's root certificate:

```yaml
services:
  stellwerk:
    # …
    environment:
      STELLWERK_CA_CERT: /caddy/pki/authorities/local/root.crt
    volumes:
      - stellwerk:/data
      - caddy_data:/caddy:ro    # the volume where Caddy keeps /data
```

??? note "Why this is safe, and how to check the fingerprint"

    The fingerprint comes from the UI, which you opened over a connection you already trust, so a machine in between can't slip in its own CA.

    `openssl x509 -in root.crt -noout -fingerprint -sha256` shows the same fingerprint as the dialog, without the colons.

## Firewall { #firewall }

Open on the server:

- **443/tcp** to the proxy (or 8080/tcp if you stay on the LAN without a proxy);
- **22001/tcp** to the hub;
- **5353/udp** only on the LAN, if you want to pair without a code.

Syncthing's local and global discovery and relays are off on the hub and every agent: the devices connect directly to the hub address, to nothing else.

## Health check { #health-check }

`GET /api/health` answers `200` when database and hub Syncthing respond, otherwise `503`. It needs no login and says nothing else. Point external monitoring at it.

??? note "Docker shows `starting` for a long time"

    The image runs `stellwerk healthcheck`, which asks the server at `--listen`, as its `HEALTHCHECK`, so `docker ps` shows `healthy`. For the first 31 minutes a silent server counts as `starting`, not `unhealthy`.

    The reason: after an update the hub Syncthing may first migrate its database, for up to 30 minutes. With its first answer the server counts as `healthy`, so this delays nothing.

## Forgot the admin password? { #das-admin-passwort-zurucksetzen }

On the server, run `stellwerk set-password`; in the container:

```bash
docker compose exec -T stellwerk stellwerk set-password <<< 'new password'
```

It signs out every session.

## Moved to other pages { #moved }

- <a id="agent-on-a-device"></a>**Agent on a device**, by hand, Windows installer: [Install the agent](agent.md#agent-on-a-device).
- <a id="updating"></a>**Updating** server, agents and Syncthing: [Update Stellwerk](updating.md#updating).
- <a id="going-back"></a>**Going back** to an older version: [Going back](updating.md#going-back).
- <a id="sichern-und-wiederherstellen"></a>**Backup and restore:** [Back up and restore](backup.md#sichern-und-wiederherstellen).
