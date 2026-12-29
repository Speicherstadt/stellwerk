---
title: "Development: build, test and release"
description: >-
  Build and run Stellwerk from source: repository layout, prerequisites, tests, continuous
  integration, releases and how to change the Syncthing version.
---

# Development

How the repository is laid out, how you build and run Stellwerk from source, how it is tested and
how a release is made. How a contribution comes together is described in
[Contributing](mitwirken.md), the rules for code and agents in
[AGENTS.md](https://github.com/Speicherstadt/stellwerk/blob/main/AGENTS.md); they apply to humans
too.

## Repository { #repository }

| Path | What |
|---|---|
| `crates/protocol` | agent-server messages and desired state; knows devices, folders, modes and paths, not Syncthing |
| `crates/engine` | everything around Syncthing: pinned version, download, REST client, reconciler, monitor, conflict and version files |
| `crates/agent` | `stellwerk-agent`: pairing, connection, service, `status`, tray; `src/bin/background.rs` is the Windows program without console |
| `crates/zentrale` | `stellwerk`: the server with axum, SQLite, desired states, hub, pairing, mDNS and the embedded UI |
| `web/` | the UI: React, TanStack Router and Query, Tailwind, Paraglide; demo data in `src/demo/` |
| `e2e/` | Playwright tests and screenshots in demo mode; `tests/server/` against the normal build |
| `docker/Dockerfile` | the server's image |
| `installer/windows/` | the NSIS script of the Windows installer |
| `scripts/` | smoke tests for service and installer that CI runs on real systems |
| `docs/` | this documentation |
| `website/` | builds `docs/` with Astro Starlight and [`@speicherstadt/docs`](https://github.com/Speicherstadt/bausteine) |

## Prerequisites { #voraussetzungen }

- Rust stable (the workspace needs at least 1.94, edition 2024)
- [Bun](https://bun.com) (the version in `packageManager` of `package.json`): installs the packages
  and runs the scripts, Vite and the Playwright runner
- for the dependency check: `cargo install --locked cargo-deny`

## Building { #building }

```bash
bun install
bun run --filter web build       # web/dist, embedded in the server's release build
cargo build --release            # target/release/stellwerk and stellwerk-agent
docker build -f docker/Dockerfile -t tristanteu/stellwerk .   # the image, with UI
```

A release build of the server made before `web/dist` existed answers every page with a note to
build the UI first. Debug builds read `web/dist` from disk at runtime.

## Running locally { #lokal-starten }

**Just the UI**, with demo data, without Rust or Syncthing:

```bash
bun run dev:demo                 # http://localhost:5173
```

**A real server and an agent** on one machine, with ports that don't get in the way of a
Syncthing you run yourself:

```bash
# once: the admin password
cargo run -p stellwerk-zentrale -- --data-dir /tmp/stw/zentrale set-password <<< 'dev'

# terminal 1: the server (:8080) and the UI with hot reload (:5173, /api forwarded to :8080)
bun run dev

# terminal 2: an agent, after “Pair device” in the UI
cargo run -p stellwerk-agent -- --data-dir /tmp/stw/agent join --server http://127.0.0.1:8080 <CODE>
cargo run -p stellwerk-agent -- --data-dir /tmp/stw/agent run --name dev-agent
```

`bun run dev` runs the server and the Vite dev server side by side (`dev:server`, `dev:web` in `package.json`), each line prefixed with its name (server on 8080, hub on 22101, `--lan-pairing false`). If one fails, the other stops; Ctrl+C and Ctrl+Z reach both, `fg` resumes them.

Two agents on one machine need two data directories. Never start a test Syncthing on 8384 or
22000, and never touch a Syncthing you didn't start yourself.

## The look { #the-look }

Colours, radii and fonts come from [`@firsttris/design`](https://github.com/firsttris/design), its cyan palette (`cyan.css`), shared with [Spielstand](https://github.com/firsttris/spielstand) and, with an amber accent, Haul and Namarr. The package checks contrast (WCAG AA) in both themes.

- **Tokens:** `web/src/styles.css` maps them to the components' names (`background`, `muted`, `warn` …), only in `@theme inline`, as the package already defines some on `:root`.
- **Theme:** `data-theme` on `<html>` (`auto`, `light`, `dark`; `lib/theme.ts`). `public/theme-init.js` sets it before first paint; a classic script, as the CSP allows no inline one.
- **Sidebar:** `components/sidebar.tsx`, `app-switches.tsx` and `layout.tsx`; on a phone (`compact`) it is in the menu. The login card has the same head (`brand.tsx`).

## Tests { #tests }

| Command | What runs |
|---|---|
| `cargo test` | unit and integration tests against real Syncthing; details below |
| `bun run --filter web check` | Biome, `tsc --noEmit`, Vitest, `vite build` |
| `bun checks` | size, UI texts, import cycles, `let`, axe coverage; details below |
| `bun run e2e` | Playwright against the demo build and, in `tests/server/`, the normal build; details below |
| `bun run --filter e2e test:real` | one browser run against the real server; details below |
| `bun run build && bun run check:dist` (in `website/`) | the docs, with broken links and anchors as errors |
| `cargo deny check advisories licenses sources` | crates against `deny.toml`; details below |
| `bun audit` | packages in `bun.lock` against known advisories |

- **`cargo test`:** the pinned Syncthing is downloaded once to `.syncthing-cache/`. On Linux also the tray icon on a private session bus; it needs `dbus-daemon`, skipped without it outside CI.
- **`bun checks`:** [checks from firsttris/workflows](https://github.com/firsttris/workflows#checks) with `checks.json`: files over 400 lines, UI texts, cycles between `web/src` folders, `let` outside tests, router pages in the axe test.
- **Old findings** are listed in `.checks/` and may only shrink. `bun checks pr` hints at the branch, e.g. a function grown past 80 lines.
- **`bun run e2e`:** runner and Vite on Bun, with axe on every page in light and dark and every page at 375 px without sideways scrolling.
- **E2E settings:** `PW_CHROMIUM=/path/to/chrome` outside the Playwright image; `PW_PORT` if 4173 or 4174 is taken (it uses that port and the next).
- **`test:real`:** log in, create a folder and token, log out. Needs `bun run --filter web build`, then `cargo build -p stellwerk-zentrale`.
- **`test:real` settings:** a release build in `target/` goes first (`STELLWERK_BIN` picks another); port 4175 (`PW_PORT`). CI runs it against the image (`STELLWERK_URL`).
- **`cargo deny`:** [RustSec advisories](https://rustsec.org/), licenses that don't fit [`LICENSE`](https://github.com/Speicherstadt/stellwerk/blob/main/LICENSE) and [`NOTICE`](https://github.com/Speicherstadt/stellwerk/blob/main/NOTICE), sources other than crates.io. A `path` copy isn't checked; an exception needs its reason.

## API contract and integration tests { #api-contract }

The API's answers are declared twice, in Rust and in `web/src/api/types.ts`. `contract_tests.rs` in `crates/zentrale/src/api/` compares filled answers with `web/src/api/contract.json`; `contract.test.ts` reads it with the UI's schemas and fails on a field they do not know.

After an API change, run `UPDATE_CONTRACT=1 cargo test -p stellwerk-zentrale contract`. The plain list of Proton prefixes and the device search are not covered; the UI does not use them.

The integration tests are the roadmap's milestones:

| Test | Shows |
|---|---|
| `engine/tests/phase0_gate.rs` | the reconciler sets up two Syncthings and a file arrives |
| `zentrale/tests/pairing.rs` | a device pairs with a code and syncs with the hub |
| `zentrale/tests/lan_pairing.rs` | a device without a code waits, gets approved and syncs |
| `zentrale/tests/phase1_gate.rs` | three nodes; a device that was offline catches up on files and configuration |
| `zentrale/tests/phase2_gate.rs` | a conflict is resolved on the hub and a version restored |
| `zentrale/tests/api.rs` | login, CSRF, folders, drafts and pairing codes over HTTP |

Every Syncthing in a test runs with `SpawnOptions::isolated`: random ports on 127.0.0.1, no
discovery, no relays.

## Continuous Integration { #continuous-integration }

| Workflow | When | Does |
|---|---|---|
| `ci.yml` | pushes to `main`, pull requests; not for docs, `website/`, skills or `werkbank.json` only | Rust on three systems, service smoke test, web checks, `bun checks`, E2E, Docker image with `test:real` |
| `deny.yml` | dependency changes, Mondays, by hand | `cargo deny` and `bun audit`; not in `ci.yml`, so a new advisory holds up no release |
| `pr-regeln.yml` | every pull request, drafts too | the [rules](mitwirken.md#automatische-pruefungen); `pr-regeln-kommentar.yml` posts them |
| `board.yml`, `uebernehmen.yml` | issues and pull requests | board cards, `/übernehmen` and `/freigeben`; nothing without a board in `werkbank.json` |
| `agents.yml` | pushes to `main`, `release.yml`, by hand | agents, Windows installer and its test, `SHA256SUMS`, install scripts |
| `docs.yml` | `main` and pull requests changing `docs/`, `website/`, `web/` | builds and checks the website and demo; publishes from `main` |
| `screenshots.yml` | after a release if pictures changed, or by hand | regenerates the images in `docs/` and commits them |
| `bump.yml` | by hand | bumps the version and tags it, which starts `release.yml` |
| `release.yml` | tag `vX.Y.Z`, or by hand | CI, agents, GitHub release, image; closes `Umgesetzt` issues |

A pull request runs only the jobs it can break (`scripts/ci-changes.sh`): a change only in `web/` skips Rust, unless it is `contract.json`, and one only in `crates/` skips the UI checks. The image is built only if a file it needs beyond the code changed, e.g. `docker/`, a lockfile, a `package.json`, `e2e/real` or `ci.yml`.

The reusable parts (bump, “tested on main”, Docker release, screenshots) come from
[firsttris/workflows](https://github.com/firsttris/workflows).

## Third-party licenses { #licenses }

Every release build makes the list from `Cargo.lock` and `bun.lock` (`scripts/third-party-licenses.py`, `web/licenses.mjs`). The agent prints it with `stellwerk-agent licenses`; the image has `/usr/share/doc/stellwerk/THIRD-PARTY-LICENSES.txt` ([`NOTICE`](https://github.com/Speicherstadt/stellwerk/blob/main/NOTICE)).

A library without a license text fails CI, except an MIT package of the web UI, which gets the standard text. To see an agent's list from your own build:

```sh
scripts/third-party-licenses.py stellwerk-agent x86_64-unknown-linux-gnu > /tmp/licenses.txt
STELLWERK_LICENSES=/tmp/licenses.txt cargo run -p stellwerk-agent -- licenses
```

## Pinned actions { #pinned-actions }

Actions and shared workflows are pinned to a commit with the version as a comment (`actions/checkout@3d3c… # v7.0.1`). Werkbank workflows need the commit once more as `werkbank-ref`.

Renovate raises third-party actions monthly, shared workflows in a separate pull request that waits for a person. Actions inside a shared workflow still follow tags.

## Making a release { #ein-release-machen }

1. **Actions → Bump version → patch/minor/major.** It sets the version in `Cargo.toml`, `web/package.json` and `e2e/package.json`, commits and tags `vX.Y.Z`.
2. **The tag starts `release.yml`.** It runs CI only if `main` wasn't green for the commit before.
3. **Publishing** needs green checks, too. Agents come first, then the image: the GitHub release gets agents, installer, scripts and `SHA256SUMS`. So `latest` never points to a version without agents.

The image goes to `tristanteu/stellwerk` and `ghcr.io/speicherstadt/stellwerk` for `linux/amd64` and `linux/arm64`, tagged `x.y.z`, `x.y`, `latest`. Started by hand on `main`, `release.yml` publishes only `edge`, a dry run.

Secrets: `DOCKER_PAT` (Docker Hub access token for `tristanteu`). GHCR uses the workflow's own token.

## Changing the Syncthing version { #die-syncthing-version-andern }

Version and SHA-256 per platform are in `crates/engine/src/pin.rs`. Syncthing's sources (`lib/config`, `lib/api`) are the reference for everything the engine relies on.

- **Automatic:** Renovate (`.github/renovate.json5`) opens a pull request per release. There `syncthing-pin.yml` checks the signature of Syncthing's release key (`.github/syncthing-release-key.asc`) on `sha256sum.txt.asc`, fills in the checksums and starts CI.
- **By hand:** enter version and the checksums that `scripts/verify-syncthing-sums.sh sha256sum.txt.asc` prints, then run `cargo test`.

The integration tests must be green with the new version.

## Documentation { #dokumentation }

```bash
cd website
bun install
bun run dev                      # http://localhost:4321/stellwerk/, reloads on changes
```

Every page in `docs/` needs a `description:` in its front matter, and a new page is added to the
menu in `website/src/nav.ts`.

README and docs are in plain English addressing “you” ([Language](mitwirken.md#language)). The German pages in `docs/de/` (`index.md`, `overview.md`, `hosted.md`; “du” and the terms of `web/messages/de.json`) keep the anchors of the English ones; change them in the same pull request. Every section heading keeps a fixed anchor `{ #id }`, so links from pages, README, code and outside keep working.

- **Images** come from `bun run screenshots` or **Actions → Update screenshots**; never edit them by hand. The same command then takes the German pictures that `docs/de/` links to into `docs/de/`.
- **Social preview:** the same command makes `docs/social-preview.png` (1280 × 640); upload it under **Settings → General → Social preview** when changed.
- **Links** between pages are relative (`installation.md#…`); README links go to the published site.
