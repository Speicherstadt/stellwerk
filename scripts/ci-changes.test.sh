#!/usr/bin/env bash
# Prüft scripts/ci-changes.sh in einem leeren Repository: Doku und ihre Website bauen nichts, ein Teil des Codes nur
# seine Jobs. Aufruf ohne Argumente; braucht nur git.
set -euo pipefail

script=$(cd "$(dirname "$0")" && pwd)/ci-changes.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
git init -q .
commit() { git add -A && git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m t; }
commit

expect() { # <rust> <web> <docker> <geänderte Dateien…>
    local want="rust=$1 web=$2 docker=$3" base got file
    shift 3
    base=$(git rev-parse HEAD)
    for file in "$@"; do mkdir -p "$(dirname "$file")" && echo "$RANDOM" > "$file"; done
    commit
    got=$("$script" "$base" | tr '\n' ' ')
    [[ "$got" == "$want " ]] || { echo "FAILED: $* -> $got(erwartet $want)" >&2; exit 1; }
}

expect false false false docs/index.md docs/screenshot.png
expect false false false website/astro.config.ts website/bun.lock website/package.json
expect false true false website/src/nav.ts web/src/app.tsx
expect true false false website/src/site.ts crates/engine/src/lib.rs
expect true true true unbekannt/datei Cargo.lock
echo "ci-changes.sh: ok"
