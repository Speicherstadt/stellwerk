//! Task Scheduler task that starts the windowless agent at logon (`schtasks`).

use std::path::Path;
use std::time::Duration;

use anyhow::Context;

use super::definitions::{BACKGROUND_EXE, TASK_NAME, task_is_outdated, task_xml};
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
    suspend();
    stop_agent(&service.data_dir)?;
    if let Err(err) = register(&background, &service.data_dir) {
        let _ = command("schtasks", &["/Change", "/TN", TASK_NAME, "/ENABLE"]);
        return Err(err);
    }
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

/// Hält die Aufgabe davon ab, den Agenten zu starten, während er gestoppt wird; der laufende
/// bleibt davon unberührt. Ohne eingerichtete Aufgabe ist nichts zu tun.
fn suspend() {
    let _ = command("schtasks", &["/Change", "/TN", TASK_NAME, "/DISABLE"]);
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
    if task_is_outdated(&task, data_dir) {
        register(&exe, data_dir)?;
        tracing::info!("renewed the task {TASK_NAME}");
    }
    Ok(())
}

/// Wer den Agenten hart beendet, etwa über den Task-Manager, lässt sein Syncthing laufen, und das
/// hält die Sperre auf seinem Verzeichnis: Kein neuer Agent käme hoch. Beendet werden nur
/// Programme aus dem Verzeichnis, in das dieser Agent sein Syncthing lädt; einen zweiten Agenten
/// darauf schließt [`crate::lock`] aus.
const END_ORPHANS: &str = "Get-Process -Name syncthing -ErrorAction SilentlyContinue | \
    Where-Object { $_.Path -and $_.Path.StartsWith($env:STELLWERK_OWN_SYNCTHING, 'OrdinalIgnoreCase') } | \
    ForEach-Object { Stop-Process -Id $_.Id -Force; Wait-Process -Id $_.Id -Timeout 10 -ErrorAction SilentlyContinue; $_.Id }";

async fn end_orphans(data_dir: &Path) -> anyhow::Result<()> {
    let own = data_dir.join("syncthing-bin").join("");
    let output = tokio::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", END_ORPHANS])
        .env("STELLWERK_OWN_SYNCTHING", own)
        .creation_flags(NO_WINDOW)
        .kill_on_drop(true)
        .stdin(std::process::Stdio::null())
        .output();
    let output = tokio::time::timeout(STOP_TIMEOUT, output)
        .await
        .context("PowerShell does not answer")??;
    let ended = String::from_utf8_lossy(&output.stdout);
    if !ended.trim().is_empty() {
        tracing::warn!(pid = %ended.trim(), "ended a Syncthing that an earlier agent left behind");
    }
    Ok(())
}

/// Ending the task would kill the agent without a signal and leave Syncthing running, so the
/// agent is asked to stop through the stop file first.
pub fn uninstall(data_dir: &Path) -> anyhow::Result<()> {
    suspend();
    stop_agent(data_dir)?;
    let _ = command("schtasks", &["/End", "/TN", TASK_NAME]);
    let _ = command("schtasks", &["/Delete", "/F", "/TN", TASK_NAME]);
    Ok(())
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
