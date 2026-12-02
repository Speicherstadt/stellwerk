<div align="center">

<h1>Stellwerk: Dateien auf allen Rechnern aktuell halten, gesteuert von einer Stelle</h1>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-dark.png">
  <img src="docs/screenshot.png" alt="Stellwerk-Übersicht: eine Matrix aus Ordnern und Geräten, die zeigt, welches Gerät jeden Syncthing-Ordner sendet, empfängt oder nicht hat, mit einem Entwurf aus zwei Änderungen, die noch angewendet werden" width="900">
</picture>

**Zentrale Weboberfläche für Syncthing auf deinem Server: Open Source, ohne Cloud und ohne Fileserver.**

Projektordner, Vorlagen und Pläne im Büro wie auf dem Laptop an der Baustelle. Du legst einmal fest, wer welchen
Ordner bekommt, ohne auf jedem Rechner „annehmen“ zu klicken.

![Status: Beta](https://img.shields.io/badge/Status-Beta-orange)
[![CI](https://github.com/Speicherstadt/stellwerk/actions/workflows/ci.yml/badge.svg)](https://github.com/Speicherstadt/stellwerk/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Speicherstadt/stellwerk?logo=github&label=release)](https://github.com/Speicherstadt/stellwerk/releases/latest)
[![Lizenz: AGPL-3.0](https://img.shields.io/badge/Lizenz-AGPL--3.0-blue)](LICENSE)
[![Doku](https://img.shields.io/badge/Doku-speicherstadt.org%2Fstellwerk-4f46e5?logo=zensical&logoColor=white)](https://speicherstadt.org/stellwerk/)
[![Docker Pulls](https://img.shields.io/docker/pulls/tristanteu/stellwerk?logo=docker&logoColor=white)](https://hub.docker.com/r/tristanteu/stellwerk)

[Warum?](#warum-stellwerk) •
[Funktionen](#funktionen) •
[Schnellstart](#schnellstart) •
[FAQ](#faq) •
[Dokumentation](https://speicherstadt.org/stellwerk/) •
[Entwicklung](#entwicklung)

🖱️ **[Demo ausprobieren](https://speicherstadt.org/stellwerk/demo/)**: mit Beispieldaten, im Browser, ohne Installation •
🖼️ **[Rundgang in Bildern](https://speicherstadt.org/stellwerk/)**

<sub>English: keep files up to date on every computer in a small business, without a cloud or a file server. A central web UI for Syncthing on your own server decides which device gets which folder and sets up both sides automatically, so nobody has to click "accept" on each machine; the server keeps a full, versioned copy of every folder. The app is in German and English; the [documentation](https://speicherstadt.org/stellwerk/) is in German.</sub>

</div>

> [!WARNING]
> **Beta:** Stellwerk wird noch stark weiterentwickelt. Vor jedem Update ein Backup machen
> ([Sichern und wiederherstellen](https://speicherstadt.org/stellwerk/installation.html#sichern-und-wiederherstellen)).

## Warum Stellwerk?

**Alle Ordner. Alle Geräte. Eine Stelle.**

Der Büro-PC, der Laptop des Chefs und das Notebook auf der Baustelle brauchen dieselben Pläne,
Vorlagen und Projektordner. [Syncthing](https://syncthing.net) gleicht Ordner direkt zwischen den
Rechnern ab, hat aber keine zentrale Verwaltung: Jedes Gerät wird in seiner eigenen Weboberfläche
eingerichtet, und jede neue Freigabe muss auf der Gegenseite angenommen werden.

**Für wen?** Kleine Betriebe und Teams, die dafür weder ein Cloud-Abo noch einen Fileserver mit VPN
wollen, und alle, die mehrere Rechner verwalten, auch die eigenen.

- **Einmal einrichten, auf dem Server**: Gerät koppeln, Ordner, Modus und Pfad wählen; beide
  Seiten werden automatisch eingerichtet.
- **Kein Stillstand, wenn ein PC aus ist**: Der Server ist Mitglied in jedem Ordner und hält eine
  vollständige Kopie, so erreichen Änderungen ein Gerät, sobald es wieder an ist.
- **Klare Übersicht**: Ordner × Geräte als eine Matrix, der Sync-Status auf einen Blick.
- **Syncthing überträgt**: bewährt und verschlüsselt; Stellwerk steuert es nur.

## Funktionen

Kurz je Bereich; die Details stehen auf der verlinkten Seite der [Dokumentation](https://speicherstadt.org/stellwerk/).

| Bereich | Was Stellwerk kann |
|---|---|
| 🗺️ [Eine Matrix für alles](https://speicherstadt.org/stellwerk/user-guide.html#the-matrix) | Ordner × Geräte, ein Klick pro Zelle für beide Richtungen, nur senden, nur empfangen oder aus; den Ordner auf einem PC wählst du per Klick durch seine Verzeichnisse; Änderungen sammeln sich als Entwurf und gehen als eine nummerierte Revision hinaus; ein ausgeschaltetes Gerät holt auf, sobald es wieder an ist |
| 🔗 [Koppeln, ohne auf jedem PC zu klicken](https://speicherstadt.org/stellwerk/user-guide.html#pair-device) | Ein Befehl pro Gerät mit einem Code, der 15 Minuten gilt, auch hinter eigener CA; im LAN ohne Code über mDNS; der Agent startet bei der Anmeldung ohne Administratorrechte unter Linux, macOS und Windows und meldet sich mit seinem eigenen Ed25519-Schlüssel an; API-Tokens für Skripte, nur lesend oder mit dem Recht, Ordner und Freigaben zu verwalten |
| 🤖 [Claude und andere Assistenten (MCP)](https://speicherstadt.org/stellwerk/user-guide.html#claude-code-and-other-assistants-mcp) | MCP-Server unter `/mcp` eingebaut: Der Assistent sucht auf dem Gerät nach dem Namen, legt den Ordner an und zeigt eine Vorschau mit der Größe; nur ein Token mit Verwaltungsrecht wendet an, Geräte, Koppeln und Löschen bleiben der Anmeldung im Browser vorbehalten |
| 🗄️ [Der Server hat alles](https://speicherstadt.org/stellwerk/user-guide.html#overview) | Vollständige Kopie jedes Ordners mit Versionen für ein Jahr; Live-Status je Ordner und Gerät und ein Aktivitätsverlauf; [Konflikte](https://speicherstadt.org/stellwerk/user-guide.html#conflicts) nebeneinander mit Diff, jede ältere Version wiederherstellbar; Deutsch und Englisch, hell und dunkel; das eigene Syncthing des Agenten fasst eines, das du schon betreibst, nie an |

## Screenshots

<table>
  <tr>
    <td width="50%"><a href="docs/screenshot-devices.png?raw=true"><img src="docs/screenshot-devices.png" alt="Geräteliste mit Geräten online und offline, den Ordnern auf jedem Gerät und der Version des Agenten"></a><br><sub><b>Geräte</b>: online oder offline, ihre Ordner und die Version des Agenten</sub></td>
    <td width="50%"><a href="docs/screenshot-pairing.png?raw=true"><img src="docs/screenshot-pairing.png" alt="Dialog zum Koppeln mit dem Befehl für den Agenten und einem Einmal-Code, wartend auf das neue Gerät"></a><br><sub><b>Gerät koppeln</b>: ein Befehl mit einem Einmal-Code</sub></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/screenshot-folder.png?raw=true"><img src="docs/screenshot-folder.png" alt="Ordnerseite mit dem Modus und dem lokalen Pfad des Ordners auf jedem Gerät"></a><br><sub><b>Ordner</b>: Modus und lokaler Pfad auf jedem Gerät</sub></td>
    <td width="50%"><a href="docs/screenshot-conflict.png?raw=true"><img src="docs/screenshot-conflict.png" alt="Ein Syncthing-Konflikt nebeneinander mit einem zeilenweisen Diff und der Wahl, eine oder beide Fassungen zu behalten"></a><br><sub><b>Konflikt</b>: beide Fassungen nebeneinander, eine oder beide behalten</sub></td>
  </tr>
</table>

## Stellwerk und die Alternativen

Stellwerk ist für einen Admin gemacht, der alle Geräte, ob im Betrieb oder die eigenen, über den
eigenen Server abgleichen will.

| | Was es ist | Worin Stellwerk sich unterscheidet |
|---|---|---|
| [Syncthing](https://syncthing.net) allein | Peer-to-Peer-Sync, auf jedem Gerät eingerichtet | eine Stelle, um alle Geräte einzurichten, ein Server, der immer in jedem Ordner ist |
| [Resilio Sync](https://www.resilio.com) mit Management Console | Sync mit zentraler Verwaltung | Open Source und kostenlos; keine kommerzielle Lizenz nötig |
| [Seafile](https://www.seafile.com) | selbst gehosteter Server für Sync und Freigaben mit eigenen Clients | nutzt Syncthing; normale Ordner auf jedem Gerät, kein eigenes Speicherformat |
| [Nextcloud](https://nextcloud.com) | selbst gehostete Cloud-Suite mit Datei-Sync | macht nur Sync; direkte Übertragung im LAN über Syncthing |
| [SyncWings](https://forum.syncthing.net/t/syncwings-web-ui-for-syncthing-filestash-single-or-multi-user-easy-file-management-looking-for-testers/25202) | Web-Dateimanager auf Syncthing-Instanzen | verwaltet das Syncthing auf jedem Gerät, nicht nur auf dem Server |

## Schnellstart

Stellwerk läuft als ein Container (`tristanteu/stellwerk`, amd64 und arm64) auf einem Linux-Server mit Docker oder Podman:
ein NAS, ein Mini-PC, ein Raspberry Pi 4/5, ein VPS. Geräte: Linux, Windows und macOS.

Keinen eigenen Server oder keine eigene IT? Stellwerk gibt es auf Anfrage [gehostet](https://speicherstadt.org/stellwerk/hosted.html) oder über einen IT-Dienstleister aus dem [Partnerprogramm](https://speicherstadt.org/partner/).

Such dir den Weg aus, der zu deinem Server passt:

- **Docker Compose:** eine `compose.yaml` mit dem Image, den Ports 8080 (Weboberfläche und Agenten) und 22001
  (Sync-Port des Hubs) und `STELLWERK_HUB_ADDRESS`, der Adresse, unter der deine Geräte den Server erreichen; dann
  `docker compose up -d` und das Passwort mit `stellwerk set-password` setzen. Datei und Befehle stehen unter
  [Erste Schritte](https://speicherstadt.org/stellwerk/getting-started.html), für den Betrieb hinter HTTPS unter
  [Docker Compose](https://speicherstadt.org/stellwerk/installation.html#docker-compose).
- **Podman Quadlet oder Programmdatei:** [Podman Quadlet](https://speicherstadt.org/stellwerk/installation.html#podman-quadlet)
  und [Zentrale als Programmdatei](https://speicherstadt.org/stellwerk/installation.html#zentrale-als-programmdatei).
- **Von einem Agenten:** Gib Claude Code oder einem anderen Coding-Agenten dieses Repository und SSH-Zugang zu deinem
  Server und sag: „Setz Stellwerk auf meinem Server auf, nach der [Installationsanleitung](https://speicherstadt.org/stellwerk/installation.html).“
  Läuft es, füge den MCP-Server der Zentrale mit dem Befehl, der beim Anlegen eines Tokens erscheint,
  zu Claude Code hinzu und sag dann „Synchronisiere Game of Thrones vom NAS auf meinen Laptop“.

Danach öffnest du die Weboberfläche (etwa `http://nas.local:8080`), klickst auf **Gerät koppeln** und führst den
einen angezeigten Befehl auf jedem Gerät in einem Terminal aus, als normaler Benutzer. Er lädt den Agenten
herunter, koppelt ihn und startet ihn. Unter Windows zeigt der Dialog dasselbe als PowerShell-Befehl; außerdem gibt
es einen Installer, der nach Adresse und Code fragt. Reverse Proxy mit HTTPS, Backups und Updates stehen in der
[Installationsanleitung](https://speicherstadt.org/stellwerk/installation.html).

> **Vor v1.0**: Jedes [Release](https://github.com/Speicherstadt/stellwerk/releases) veröffentlicht
> das Image `tristanteu/stellwerk` und enthält die Agenten. Alles funktioniert und ist unter Linux,
> Windows und macOS getestet; das Selbst-Update des Agenten unter Windows ist das letzte Stück vor v1.0
> ([Roadmap](https://speicherstadt.org/stellwerk/architecture.html#roadmap)).

## FAQ

<details>
<summary><b>Ändert es mein bestehendes Syncthing?</b></summary>

Nein. Der Agent bringt sein eigenes Syncthing mit eigener Konfiguration und eigenen Ports mit und
lässt ein Syncthing, das du schon betreibst, in Ruhe.
</details>

<details>
<summary><b>Kann ich Geräte mit normalem Syncthing einbinden, etwa ein Handy?</b></summary>

Noch nicht. Jedes Gerät braucht den Agenten, und der läuft unter Linux, Windows und macOS. Android
und iOS werden nicht unterstützt.
</details>

<details>
<summary><b>Läuft es auf einer Synology, unter Unraid oder auf einem Raspberry Pi?</b></summary>

Überall, wo Docker oder Podman unter Linux mit amd64 oder arm64 läuft: ein Raspberry Pi 4 oder 5 mit
64-Bit-System, Unraid, eine Synology mit Container Manager. Der Server braucht Platz für eine
vollständige Kopie jedes Ordners.
</details>

<details>
<summary><b>Brauchen die Geräte Administratorrechte oder offene Ports?</b></summary>

Nein. Der Agent läuft als normaler Benutzer und startet bei der Anmeldung; die Geräte verbinden sich
nur nach außen zum Server. Nur der Server braucht zwei offene Ports: den Webport (hinter HTTPS) und
den Sync-Port des Hubs.
</details>

<details>
<summary><b>Sind meine Daten verschlüsselt?</b></summary>

Bei der Übertragung ja: Syncthing verschlüsselt jede Übertragung mit TLS und nimmt nur bekannte
Geräte an; die Weboberfläche und die Verbindung der Agenten laufen über deinen HTTPS-Proxy. Auf dem
Server hält der Hub eine normale Kopie jedes Ordners, schütze den Server also wie die Geräte.
Details unter [Sicherheit](https://speicherstadt.org/stellwerk/security.html).
</details>

<details>
<summary><b>Was passiert, wenn der Server ausfällt?</b></summary>

Die Geräte behalten ihre Dateien und ihre letzte Konfiguration. Änderungen warten auf jedem Gerät
und werden abgeglichen, sobald der Server wieder da ist.
</details>

## Dokumentation

Alles im Detail, mit Suche: **[speicherstadt.org/stellwerk](https://speicherstadt.org/stellwerk/)**. Zum Einstieg
[Erste Schritte](https://speicherstadt.org/stellwerk/getting-started.html), zum Nachschlagen die
[Referenz](https://speicherstadt.org/stellwerk/reference.html) (jede Option, jeder Port, jede Datei und jede Grenze)
und die [Fehlersuche](https://speicherstadt.org/stellwerk/troubleshooting.html), zum Hintergrund
[Sicherheit](https://speicherstadt.org/stellwerk/security.html) und
[Architektur](https://speicherstadt.org/stellwerk/architecture.html).

## Entwicklung

[![Rust](https://img.shields.io/badge/Rust-axum-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178c6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![React](https://img.shields.io/badge/React-149eca?logo=react&logoColor=white)](https://react.dev)
[![TanStack](https://img.shields.io/badge/TanStack-Router%20%7C%20Query-ff4154?logo=reactquery&logoColor=white)](https://tanstack.com)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind%20CSS-06b6d4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com)
[![Vite](https://img.shields.io/badge/Vite-646cff?logo=vite&logoColor=white)](https://vite.dev)
[![SQLite](https://img.shields.io/badge/SQLite-sqlx-003b57?logo=sqlite&logoColor=white)](https://github.com/launchbadge/sqlx)

Braucht Rust (stable) und Bun.

```bash
git clone https://github.com/Speicherstadt/stellwerk && cd stellwerk
bun install && bun run dev:demo   # die Oberfläche mit Demodaten, ohne Server
cargo test                        # lädt einmal das festgelegte Syncthing und startet echte Instanzen
bun run e2e                       # Playwright gegen die Oberfläche im Demomodus
```

Eine echte Zentrale und einen Agenten lokal betreiben, die Tests und Releases:
[Entwicklung](https://speicherstadt.org/stellwerk/development.html).

| Paket | Inhalt |
|---|---|
| `crates/protocol` | Nachrichten zwischen Agent und Zentrale, Soll-Zustand |
| `crates/engine` | Steuerung von Syncthing und Reconciler |
| `crates/agent` | `stellwerk-agent` auf jedem Gerät |
| `crates/zentrale` | `stellwerk`: axum-Server, SQLite, die eingebettete Oberfläche |
| `web` | React-Oberfläche, eingebettet in die Zentrale; `src/demo/` enthält die Demodaten |
| `e2e` | Playwright-Tests gegen die Oberfläche im Demomodus |

## Mitwirken

Issues und Pull Requests sind willkommen. Ein guter Fehlerbericht nennt das Betriebssystem, die
Versionen von Stellwerk und Syncthing und was die Zentrale angezeigt hat. Wie ein Beitrag entsteht
und welche Prüfungen vorher laufen: [Mitwirken](https://speicherstadt.org/stellwerk/mitwirken.html).

---

<div align="center">

⭐ **Gefällt dir Stellwerk?** Ein [Stern auf GitHub](https://github.com/Speicherstadt/stellwerk) hilft anderen, es zu finden.

[Fehler melden oder Funktion vorschlagen](https://github.com/Speicherstadt/stellwerk/issues/new)

Weitere Open-Source-Apps für deinen eigenen Server, etwa für Buchhaltung, Mail, Office-Dokumente und mehr: **[speicherstadt.org](https://speicherstadt.org)**

<sub>Lizenz: <a href="LICENSE">AGPL-3.0</a> · © Tristan Teufel und Mitwirkende · Spiegel: <a href="https://git.speicherstadt.org/speicherstadt/stellwerk">git.speicherstadt.org</a><br>
Geänderte Fassungen, die du weitergibst oder für andere betreibst, müssen ihren Quellcode unter der AGPL anbieten.<br>
Für IT-Dienstleister und Hoster: <a href="https://speicherstadt.org/partner/">Partnerprogramm</a>.<br>
Stellwerk steht in keiner Verbindung zur Syncthing Foundation, zu Resilio, Seafile, Nextcloud oder SyncWings; die Namen sind Marken ihrer Inhaber.</sub>

</div>
