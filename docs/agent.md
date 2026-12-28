---
title: "Install the agent on Windows, Linux, macOS"
description: >-
  Pair a computer with one command or the Windows installer, run the agent in the background, or
  remove it again without losing your synced files.
---

# Agent on a device

Run one command on each computer. Android phones use an app instead: [Adding an Android phone](android.md#android-phone).

## Install with the command { #agent-on-a-device }

Click **Pair device** in the UI. It shows a command with a fresh code and the server's version in place of `X.Y.Z`. Run it on the device in a terminal, as a normal user:

=== "Linux, macOS"

    ```bash
    curl -fsSL https://github.com/Speicherstadt/stellwerk/releases/download/vX.Y.Z/install.sh | sh -s -- https://sync.example.org K7Q2-MX9P-41TZ
    ```

=== "Windows (PowerShell)"

    ```powershell
    & ([scriptblock]::Create((irm https://github.com/Speicherstadt/stellwerk/releases/download/vX.Y.Z/install.ps1))) https://sync.example.org K7Q2-MX9P-41TZ
    ```

The script downloads the agent of the server's version, checks it against the release's `SHA256SUMS`, pairs it and installs the service.

- **Where it goes:** `~/.local/bin/stellwerk-agent` on Linux and macOS; on Windows the [installer](#windows-installer) runs without prompts.
- **Without the code,** the device waits for approval in the UI.
- **Run again** on a paired device, the agent is updated and the pairing stays.
- **No access to `github.com`?** Install [by hand](#by-hand).

The scripts (`installer/install.sh`, `install.ps1`) are attached to every release. Is the server behind your own CA? See [Behind a private CA](installation.md#behind-a-private-ca).

## Install by hand { #by-hand }

Download the agent for the device from the release, or build it. Put it where it can stay: the service starts it from there.

=== "Linux"

    ```bash
    mkdir -p ~/.local/bin
    install -m 755 stellwerk-agent-linux-x86_64 ~/.local/bin/stellwerk-agent
    stellwerk-agent join --server https://sync.example.org K7Q2-MX9P-41TZ
    stellwerk-agent service install
    ```

    A user service stops when the user logs out. To keep the agent running without a login (a server, a PC without a screen), allow lingering once: `loginctl enable-linger $USER` (with `sudo` on some distributions).

=== "macOS"

    ```bash
    mkdir -p ~/.local/bin
    install -m 755 stellwerk-agent-macos-aarch64 ~/.local/bin/stellwerk-agent
    xattr -d com.apple.quarantine ~/.local/bin/stellwerk-agent 2>/dev/null
    ~/.local/bin/stellwerk-agent join --server https://sync.example.org K7Q2-MX9P-41TZ
    ~/.local/bin/stellwerk-agent service install
    ```

    The binary isn't notarized yet; once you remove the quarantine flag, macOS starts it. Use `-macos-x86_64` on an Intel Mac.

=== "Windows (zip)"

    Extract `stellwerk-agent-windows-x86_64.zip` to `%LOCALAPPDATA%\Programs\Stellwerk`; it contains `stellwerk-agent.exe` and `stellwerk-agent-background.exe`. In PowerShell in that folder:

    ```powershell
    .\stellwerk-agent.exe join --server https://sync.example.org K7Q2-MX9P-41TZ
    .\stellwerk-agent.exe service install
    ```

## Windows installer { #windows-installer }

`stellwerk-agent-setup-windows-x86_64.exe` does it all for the current user, without administrator rights.

!!! note "SmartScreen may warn"

    The installer isn't code-signed yet. On first start choose **More info → Run anyway**.

1. It installs both programs to `%LOCALAPPDATA%\Programs\Stellwerk`.
2. It asks for the server's address and the code (empty for pairing on the LAN).
3. It pairs the device and sets up the task.

If pairing fails, an agent that is already installed keeps running unchanged. **Settings → Apps → Stellwerk Agent → Uninstall** stops and removes it. The data directory stays, so a reinstall keeps the pairing.

Without prompts, for example for a deployment script:

```powershell
stellwerk-agent-setup-windows-x86_64.exe /S /SERVER=https://sync.example.org /CODE=K7Q2-MX9P-41TZ
```

## Running in the background { #running-in-the-background }

`stellwerk-agent service install` starts the agent now and at every login, as the current user. `service uninstall` stops the agent and its Syncthing and removes the service; the data directory stays.

`stellwerk-agent run` runs it in the foreground instead, for example to follow its log.

| System | Service | Log |
|---|---|---|
| Linux | systemd user unit `~/.config/systemd/user/stellwerk-agent.service` | `journalctl --user -u stellwerk-agent` |
| macOS | launchd agent `~/Library/LaunchAgents/io.github.firsttris.stellwerk.agent.plist` | `agent.log` in the data directory |
| Windows | task `Stellwerk\Agent` at login, starts `stellwerk-agent-background.exe` (no window) | `agent.log` in the data directory |

The service remembers the binary path and data directory. If you moved the binary, run `service install` again from the new place.

??? note "Windows: the agent comes back after you end it"

    The task also tries every minute to start the agent, which does nothing while it runs. To keep it off, disable the task or run `service uninstall`.

## Remove the agent from a device { #den-agenten-von-einem-gerat-entfernen }

1. `stellwerk-agent service uninstall` (or uninstall the Windows app).
2. Delete the binary and, to forget the pairing, the [data directory](reference.md#agent-data-directory).
3. In the UI, **Devices → Remove …**. The synced folders stay on the device as normal files.
