//! Task Scheduler task that starts the windowless agent at logon (`schtasks`).

use std::path::Path;
use std::time::Duration;

use anyhow::Context;

use super::definitions::{BACKGROUND_EXE, TASK_NAME, task_is_for, task_is_outdated, task_xml};
use super::{NO_WINDOW, Service, command, request_stop};

/// How long uninstalling waits for the agent to stop Syncthing.
const STOP_TIMEOUT: Duration = Duration::from_secs(30);

/// `DOMAIN\name` of the current user.
fn user() -> anyhow::Result<String> {
    let name = std::env::var("USERNAME")?;
    Ok(match std::env::var("USERDOMAIN") {
        Ok(domain) => format!("{domain}\\{name}"),
        Err(_) => name,
    })
}

pub fn install(service: &Service) -> anyhow::Result<String> {
    let background = service.exe.with_file_name(BACKGROUND_EXE);
    anyhow::ensure!(
        background.exists(),
        "{} is missing next to {}",
        BACKGROUND_EXE,
        service.exe.display()
    );
    std::fs::create_dir_all(&service.data_dir)?;
    // `/Run` is ignored while an older agent runs (`MultipleInstancesPolicy`); stop it first.
    while_suspended(|| {
        stop_agent(&service.data_dir)?;
        register(&background, &service.data_dir)
    })?;
    command("schtasks", &["/Run", "/TN", TASK_NAME])?;
    Ok(format!("Created the task {TASK_NAME} and started it."))
}

/// Creates the task, or replaces the one there is; a running agent keeps running.
fn register(background: &Path, data_dir: &Path) -> anyhow::Result<()> {
    // Task Scheduler reads task XML as UTF-16 with a byte order mark.
    let xml = task_xml(background, data_dir, &user()?);
    let utf16: Vec<u8> = std::iter::once(0xFEFF_u16)
        .chain(xml.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    let file = data_dir.join("task.xml");
    std::fs::write(&file, utf16)?;
    let path = file.to_string_lossy();
    let created = command(
        "schtasks",
        &["/Create", "/F", "/TN", TASK_NAME, "/XML", &path],
    );
    let _ = std::fs::remove_file(&file);
    created.map(|_| ())
}

/// Hält die Aufgabe davon ab, den Agenten zu starten, während `work` ihn stoppt; der laufende
/// bleibt davon unberührt. Scheitert `work`, ist sie wieder aktiv: Sonst käme der Agent nie zurück.
/// Ohne eingerichtete Aufgabe tun beide Befehle nichts.
fn while_suspended(work: impl FnOnce() -> anyhow::Result<()>) -> anyhow::Result<()> {
    let switch = |to: &str| {
        let _ = command("schtasks", &["/Change", "/TN", TASK_NAME, to]);
    };
    switch("/DISABLE");
    work().inspect_err(|_| switch("/ENABLE"))
}

/// See [`super::prepare`]. Nothing here keeps the agent from starting.
pub async fn prepare(data_dir: &Path) {
    let done = std::path::absolute(data_dir).map_err(anyhow::Error::from);
    let data_dir = match done {
        Ok(data_dir) => data_dir,
        Err(err) => return tracing::warn!("cannot resolve the data directory: {err:#}"),
    };
    // Zuerst die Aufgabe: Endete der Agent dabei, startete ihn schon die neue wieder.
    if let Err(err) = refresh_task(&data_dir) {
        tracing::warn!("cannot renew the task: {err:#}");
    }
    if let Err(err) = end_orphans(&data_dir).await {
        tracing::warn!("cannot look for a Syncthing left behind: {err:#}");
    }
}

/// Gibt der Aufgabe eines älteren Agenten die Definition von diesem. Nur für das Programm, das sie
/// startet, und nur wenn es sie gibt.
fn refresh_task(data_dir: &Path) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let background = exe
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(BACKGROUND_EXE));
    if !background {
        return Ok(());
    }
    let Ok(task) = command("schtasks", &["/Query", "/TN", TASK_NAME, "/XML"]) else {
        return Ok(());
    };
    if !task_is_outdated(&task) {
        return Ok(());
    }
    anyhow::ensure!(
        task_is_for(&task, data_dir),
        "it is from an older agent and does not name {}; `stellwerk-agent service install` replaces it",
        data_dir.display()
    );
    register(&exe, data_dir)?;
    tracing::info!("renewed the task {TASK_NAME}");
    Ok(())
}

/// Wer den Agenten hart beendet, etwa über den Task-Manager, lässt sein Syncthing laufen, und das
/// hält die Sperre auf seinem Verzeichnis: Kein neuer Agent käme hoch. Das Skript beendet nur eins,
/// dessen Programm und `--home` beide aus diesem Datenverzeichnis sind; was es nicht lesen kann,
/// lässt es laufen. Einen zweiten Agenten darauf schließt [`crate::lock`] aus, einen bis v0.5.0
/// ohne Sperre erkennt es am Namen: Solange noch ein Agent läuft, beendet es nichts. `\x22` ist `"`.
const END_ORPHANS: &str = r"$ErrorActionPreference = 'Stop'
$orphans = @(Get-CimInstance Win32_Process -Filter ('Name = {0}syncthing.exe{0}' -f [char]39) | Where-Object {
  $_.ExecutablePath -and $_.CommandLine -and
  $_.ExecutablePath.StartsWith($env:STELLWERK_OWN_SYNCTHING, 'OrdinalIgnoreCase') -and
  $_.CommandLine -match '\s--home\s+(?:\x22([^\x22]*)\x22|(\S+))' -and
  [string]::Equals(($Matches[1] + $Matches[2]), $env:STELLWERK_OWN_HOME, 'OrdinalIgnoreCase')
})
if ($orphans.Count -eq 0) { exit 0 }
$agents = @(Get-CimInstance Win32_Process -Filter ('Name LIKE {0}stellwerk-agent%{0}' -f [char]39) |
  Where-Object { $_.ProcessId -ne $env:STELLWERK_OWN_PID })
if ($agents.Count -gt 0) {
  'left Syncthing ' + $orphans[0].ProcessId + ' alone: agent ' + $agents[0].ProcessId + ' is running'
  exit 0
}
foreach ($orphan in $orphans) {
  Stop-Process -Id $orphan.ProcessId -Force
  Wait-Process -Id $orphan.ProcessId -Timeout 10 -ErrorAction SilentlyContinue
  'ended Syncthing ' + $orphan.ProcessId + ', left behind by an earlier agent'
}";

async fn end_orphans(data_dir: &Path) -> anyhow::Result<()> {
    let output = tokio::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", END_ORPHANS])
        .env(
            "STELLWERK_OWN_SYNCTHING",
            data_dir.join("syncthing-bin").join(""),
        )
        .env("STELLWERK_OWN_HOME", data_dir.join("syncthing"))
        .env("STELLWERK_OWN_PID", std::process::id().to_string())
        .creation_flags(NO_WINDOW)
        .kill_on_drop(true)
        .stdin(std::process::Stdio::null())
        .output();
    let output = tokio::time::timeout(STOP_TIMEOUT, output)
        .await
        .context("PowerShell does not answer")??;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        tracing::warn!("{line}");
    }
    anyhow::ensure!(
        output.status.success(),
        "PowerShell: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}

/// Ending the task would kill the agent without a signal and leave Syncthing running, so the
/// agent is asked to stop through the stop file first.
pub fn uninstall(data_dir: &Path) -> anyhow::Result<()> {
    while_suspended(|| {
        stop_agent(data_dir)?;
        let _ = command("schtasks", &["/End", "/TN", TASK_NAME]);
        let deleted = command("schtasks", &["/Delete", "/F", "/TN", TASK_NAME]);
        // Ohne eingerichtete Aufgabe scheitert das Löschen auch, und dann ist nichts zu tun.
        let exists = command("schtasks", &["/Query", "/TN", TASK_NAME]).is_ok();
        deleted
            .map(|_| ())
            .or_else(|err| if exists { Err(err) } else { Ok(()) })
    })
}

/// Stops a running agent through the stop file and waits until it has exited; returns at once
/// when none runs, as nobody would remove the stop file then.
fn stop_agent(data_dir: &Path) -> anyhow::Result<()> {
    if !agent_running() {
        return Ok(());
    }
    request_stop(data_dir, STOP_TIMEOUT)?;
    // The agent removes the stop file first, then stops Syncthing and exits; wait for that,
    // so its files are free to be deleted.
    let deadline = std::time::Instant::now() + STOP_TIMEOUT;
    while agent_running() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(500));
    }
    Ok(())
}

/// Whether the background agent still runs; by process name, as task states are localized.
/// CSV, because the table format cuts image names at 25 characters.
fn agent_running() -> bool {
    let filter = format!("IMAGENAME eq {BACKGROUND_EXE}");
    command("tasklist", &["/FI", &filter, "/FO", "CSV", "/NH"])
        .is_ok_and(|list| list.to_lowercase().contains(BACKGROUND_EXE))
}
