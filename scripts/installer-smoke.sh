#!/usr/bin/env bash
# Installs the agent with the Windows installer silently and checks that the task at logon runs and
# started Syncthing; that both come back after a crash; that an agent gives the task of an older
# version its own definition; that a pairing that fails leaves the installed agent alone; and that
# uninstalling stops and removes everything. For CI runners only: it ends every syncthing.exe. Usage: scripts/installer-smoke.sh <setup.exe>
set -euo pipefail
# Git Bash would rewrite /S, /SERVER=http://… and the like as paths.
export MSYS_NO_PATHCONV=1

setup=$1
dir="$LOCALAPPDATA/Programs/Stellwerk"
data="$LOCALAPPDATA/stellwerk-agent"

wait_for() { # <seconds> <description> <command…>
  local seconds=$1 what=$2; shift 2
  for _ in $(seq "$seconds"); do
    if "$@" >/dev/null 2>&1; then echo "ok: $what"; return 0; fi
    sleep 1
  done
  echo "timed out: $what"; tail -40 "$data/agent.log" || true; return 1
}
task_running() { schtasks /Query /TN 'Stellwerk\Agent' /FO LIST | grep -qi running; }
task_gone() { ! schtasks /Query /TN 'Stellwerk\Agent' >/dev/null 2>&1; }
# The process IDs of a program, sorted, on one line; empty when none runs.
pids() { tasklist /FI "IMAGENAME eq $1" /FO CSV /NH | tr -d '\r"' | awk -F, -v name="$1" 'tolower($1) == name { print $2 }' | sort | xargs; }
background=stellwerk-agent-background.exe
syncthing_running() { [ -n "$(pids syncthing.exe)" ]; }
syncthing_stopped() { ! syncthing_running; }
# Exactly one process of the program, and not the one with this ID.
replaced() { # <program> <old id>
  local now; now=$(pids "$1")
  [ -n "$now" ] && [ "$now" != "$2" ] && [ "${now/ /}" = "$now" ]
}
agent_stopped() { [ -z "$(pids $background)" ]; }
# Without double quotes: they would have to survive two sets of quoting rules.
task_xml="Export-ScheduledTask -TaskPath '\\Stellwerk\\' -TaskName Agent"
task_repeats() { powershell -NoProfile -Command "$task_xml" | grep '<TimeTrigger>' >/dev/null; }

# A Zentrale that is not there: the agent keeps retrying, which is all this needs.
"$setup" /S /SERVER=http://127.0.0.1:9 /CODE=ABCD-EFGH-JKLM || {
  echo "installer failed"; cat "$dir/install-error.log" || true; exit 1
}
test -f "$dir/stellwerk-agent.exe" && test -f "$dir/stellwerk-agent-background.exe"
grep -q ABCD-EFGH-JKLM "$data/agent.json"
wait_for 30 "task running" task_running
wait_for 180 "Syncthing started by the agent" syncthing_running
wait_for 5 "task repeats" task_repeats

# When Syncthing ends, the agent exits with an error, as after an update; the task starts it again.
old=$(pids syncthing.exe) agent=$(pids $background)
taskkill /F /IM syncthing.exe
wait_for 150 "agent started again after Syncthing ended" replaced $background "$agent"
wait_for 60 "Syncthing started again" replaced syncthing.exe "$old"

# An agent ended hard may leave its Syncthing behind; the next one ends that and starts its own.
old=$(pids syncthing.exe) agent=$(pids $background)
taskkill /F /IM $background
wait_for 150 "agent started again after it was ended" replaced $background "$agent"
wait_for 60 "its Syncthing replaced the one left behind" replaced syncthing.exe "$old"

# The task as agents up to v0.5.0 set it up. A self-update replaces only the programs, so the new
# agent renews the task when it starts.
powershell -NoProfile -Command "\$ErrorActionPreference = 'Stop'; \
  \$old = [regex]::Replace(($task_xml), '(?s)<TimeTrigger>.*?</TimeTrigger>', ''); \
  Register-ScheduledTask -TaskPath '\\Stellwerk\\' -TaskName Agent -Xml \$old -Force | Out-Null"
if task_repeats; then echo "the task still repeats; the test cannot show anything"; exit 1; fi
taskkill /F /IM $background
wait_for 30 "agent ended" agent_stopped
schtasks /Run /TN 'Stellwerk\Agent'
wait_for 60 "task renewed by the agent" task_repeats
wait_for 60 "agent running" syncthing_running
agent=$(pids $background)
# Longer than the interval: the renewed task must leave the running agent alone.
sleep 75
[ -n "$agent" ] && [ "$(pids $background)" = "$agent" ] || {
  echo "expected the agent $agent alone, found: $(pids $background)"; exit 1
}
echo "ok: one agent, still the same"

# Pairing again fails (no server to fetch the CA from): the installed agent keeps running.
if "$setup" /S /SERVER=http://127.0.0.1:9 /CASHA256=00; then
  echo "the installer succeeded without a server"; exit 1
fi
[ "$(pids $background)" = "$agent" ] || { echo "the failed installation stopped the agent"; exit 1; }
wait_for 5 "task kept" task_repeats

# Left from a self-update; the uninstaller removes it with the rest.
touch "$dir/stellwerk-agent.old.exe"
"$dir/uninstall.exe" /S
# The uninstaller copies itself away and returns at once.
wait_for 60 "task removed" task_gone
wait_for 60 "Syncthing stopped with the agent" syncthing_stopped
wait_for 30 "programs removed" test ! -e "$dir"
# Longer than the interval: nothing may bring an uninstalled agent back.
sleep 75
[ -z "$(pids $background)$(pids syncthing.exe)" ] || { echo "the agent came back"; exit 1; }
echo "installer smoke test passed"
