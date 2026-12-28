---
title: "Login, API tokens and device pairing"
description: >-
  How the admin login, API tokens, pairing codes and device keys are protected, and which limits guard
  the agents' WebSocket from strangers.
---

# Login, tokens and pairing

Who gets into the web UI, the API and the agents' connection, and what stops everyone else. The bigger picture is in [Security](security.md).

## Admin login { #admin-anmeldung }

- **One admin,** with a password stored as an **argon2id** hash. It is only set on the server (`stellwerk set-password`), never over the web.
- **Use a long password.** There is no lockout. If the login is public, consider restricting it in the proxy, e.g. only from your VPN.
- **No limit per sender:** Stellwerk doesn't slow down each sender separately; set such a limit at the proxy.
- **Every answer carries security headers,** with or without a proxy (below). HSTS is up to the proxy that terminates TLS.

??? note "Which security headers"

    A `Content-Security-Policy` allows scripts only from the server and no framing (`frame-ancestors 'none'`, plus `X-Frame-Options: DENY` for older browsers). Also `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`.

### Session and cookie { #session }

- A login creates a random session token. The cookie is `HttpOnly`, `SameSite=Strict` and, behind HTTPS (`X-Forwarded-Proto: https`), `Secure`.
- The database stores only the token's hash. Sessions last 30 days; a new password ends all of them.
- Behind several proxies that pass on a list, the first entry counts, for `X-Forwarded-Host` too.
- Behind a TLS proxy, the cookie only gets `Secure` if the proxy sets `X-Forwarded-Proto: https`, as the [proxy examples](installation.md#reverse-proxy-and-tls) do.
- Every change needs the `X-CSRF-Token` header with a second token from the login, so another website can't make your browser change anything.

### Wrong passwords are slowed down { #delays }

- Passwords are checked one after another. A wrong one is answered only after half a second, twice as long with each further failure in a row, up to 8 seconds.
- These delays run one after another too, so parallel guesses are answered no faster than serial ones.
- The right password waits only for checks ahead of it, not for others' delays.
- The delays don't limit someone who sends the next guess without waiting for the answer; only the checks one after another do.

??? note "Your own login is slow or stuck"

    Many guesses at once can hold up your login, because each earlier one is checked first, and your own typo waits behind their delays. Reload the page and try again.

??? note "Why there is no limit per sender"

    Behind the proxy, every request comes from its address. The sender's address is only known if the proxy passes it in `X-Forwarded-For`. Unless the proxy overwrites that header, a guesser can fake a new one every time.

    Stellwerk would need a setting for which proxy to trust. The proxy knows the real address, so a limit per sender belongs there.

### The live connection { #live-websocket }

The UI's WebSocket (`/api/ws`) checks the session before every update and closes as soon as it is gone (sign-out, expiry, new password). It refuses (`403`):

- a page whose `Origin` names a different host, even another subdomain of the same domain, where the browser still sends the `SameSite=Strict` cookie; behind a proxy, `X-Forwarded-Host` counts as the own host;
- where the proxy sends `X-Forwarded-Proto`, a page over another scheme (`http` next to `https`). `wss` and `ws`, which Traefik sends, count as `https` and `http`.

## API tokens { #api-tokens }

!!! warning "Treat a Manage token like the admin password"

    It can share a folder with any paired device, under any path there. Use **Read** where that is enough.

- **Create them** in the web UI under **API tokens**: 32 random bytes with the prefix `stw_`. The database stores only the SHA-256; the UI shows the token once.
- **Send** as `Authorization: Bearer …`. The browser never sends it on its own, so it needs no CSRF token.
- **One per script and assistant,** named after where it is used. Revoke those you no longer need; the list shows the last use.
- **A new admin password** revokes every token, because whoever knew the old one could have created one.

### What a scope allows { #scopes }

- **Read** sees the overview, status, activity, leftovers on the server and folders on the devices. **Manage** also creates and renames folders, sets ignore patterns and applies shares.
- **No token** can remove or block devices, pair, delete folders or leftovers, handle conflicts or versions, or manage tokens (`403`). So a leaked token can't let a device in, throw one out or thin out the history.
- Changes to versions include how long the hub keeps them: shorter deletes old ones, off keeps no new ones.
- Every change a token makes to folders and shares is logged with its name. Read tokens see these names too.

### Ignore patterns can't point outside { #ignore-includes }

A new pattern can't name a file outside the folder (`#include ../…`), with a token or in the browser; one already set stays.

This doesn't cover what an included file inside the folder leads to: a symbolic link or another `#include` can still make Syncthing read a file elsewhere. So errors leave out lines from included files; only a pattern set in Stellwerk is quoted.

### The MCP server { #mcp }

The server at `/mcp` accepts only API tokens, never the session cookie, and offers each token only the tools of its scope. It rejects requests whose `Origin` names another host, so a web page can't reach it through your browser.

An assistant with **Manage** can set up any share a person could in the matrix. Claude Code asks before every tool that changes something, so leave that prompt on for `apply_shares`.

## Pairing and device sign-in { #koppeln-und-anmeldung-der-gerate }

### One-time code { #pairing-code }

Random, valid for 15 minutes, usable once; the database stores only its hash. It proves to the server that whoever runs `join` was allowed to pair.

### Device key { #device-key }

- `join` creates an **Ed25519** key pair; the private key stays in `agent.json`, readable only by the user (file mode `600` on Linux and macOS).
- On every connection the server sends a new random nonce. The agent signs it with everything else in its hello: code, Syncthing device ID, name, operating system, versions.
- So a recorded sign-in can't be replayed. Someone who can read and change an `http://` connection can't keep the signature and insert their own Syncthing ID, or put the code into a hello of their own.

!!! warning "Use HTTPS where the network isn't trusted"

    On `http://` the pairing code can still be read.

After the first sign-in the code is dropped; the key alone identifies the device.

??? note "Every device needs its own Syncthing ID"

    A device reporting another device's ID (a copied Syncthing home) is rejected, and so is an invalid ID. Check digits are checked at every sign-in, because the hub's Syncthing refuses a whole folder if one device ID in it is invalid. An invalid ID stored by an older version leaves out only that device, noted in the activity log.

### Pairing on the LAN without a code { #lan }

A device without a code only waits. The UI shows its key's **fingerprint** (the first 8 bytes of the SHA-256 of the key, e.g. `3F2A-91BC-04DE-77A1`), and `join` shows the same on the device.

!!! warning "Approve only if both match"

    Otherwise someone else on the network could pose as your device.

`--lan-pairing false` turns pairing without a code off.

### Blocking and removing { #blocking }

A blocked device is rejected at sign-in, gets no desired state and is dropped by the hub as a peer, so it can't sync. A removed device's key is unknown; it would have to be paired again.

### Limits on the agents' WebSocket { #grenzen-am-websocket }

Anyone who reaches the web port can open `/api/agent/ws`, so what arrives there is limited:

| What | Limit | Beyond it |
|---|---|---|
| connections without a valid, signed hello | 128 at once | the oldest is closed, so connections that just stay open don't keep a paired device out |
| time to send that hello | 30 seconds | the connection is rejected |
| one incoming message before welcome, including while waiting for approval | 4 KiB | the connection closes |
| one incoming message after welcome | 16 MiB | the session ends |
| device name in the hello | 255 bytes | the hello is rejected, and the device doesn't show up as waiting |
| operating system | 32 bytes | same |
| agent and Syncthing version | 64 bytes each | same |
| Syncthing device ID | 63 bytes | same |

Both message size limits apply to the whole message, even if it arrives in fragments. The server checks the size of each frame before reserving space for its payload.

!!! warning "No rate limit per address: set one at the proxy if the port is public"

    Whoever opens about 128 new connections within one round trip of a device (2,500 per second at 50 ms, 640 at 200 ms) can push it out while it signs in. A single computer can do that. Behind a reverse proxy the server only sees the proxy's address.
