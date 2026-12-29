---
title: "Doku: Stellwerk einrichten und betreiben"
description: >-
  Der Weg durch die Stellwerk-Doku: Server installieren, Geräte koppeln, Ordner teilen, sicher
  betreiben und verstehen, wie Syncthing gesteuert wird.
---

# Übersicht { #overview }

Stellwerk ist eine zentrale Weboberfläche für Syncthing auf deinem eigenen Server: ein Gerät einmal koppeln, dann an einem Ort festlegen, welche Ordner es bekommt. Neu hier? Beginne mit den [ersten Schritten](../getting-started.md) oder probiere die <a href="../demo/">Demo</a> im Browser aus. Die verlinkten Seiten sind auf Englisch, außer [Gehostet](hosted.md).

## Einrichten { #set-up }

<div class="grid cards" markdown>

- :material-rocket:{ .lg .middle } **[Erste Schritte](../getting-started.md)**

    ---

    Von null zum ersten synchronisierten Ordner

- :material-server-outline:{ .lg .middle } **[Server installieren](../installation.md)**

    ---

    Docker, Podman oder Binary, HTTPS, Firewall · [Gehostet](hosted.md)

- :material-monitor:{ .lg .middle } **[Agent installieren](../agent.md)**

    ---

    Linux, macOS, Windows · [Android-Handy](../android.md)

</div>

## Benutzen { #use }

<div class="grid cards" markdown>

- :material-grid:{ .lg .middle } **[Übersicht und Matrix](../user-guide.md)**

    ---

    Wer welchen Ordner bekommt und was dich braucht

- :material-monitor:{ .lg .middle } **[Geräte und Koppeln](../devices.md)**

    ---

    Koppeln, sperren, entfernen · [Tray-Symbol und Status](../on-a-device.md)

- :material-folder-outline:{ .lg .middle } **[Ordner](../folders.md)**

    ---

    Versionen wiederherstellen, Dateien ignorieren, Ordner entfernen

- :material-call-split:{ .lg .middle } **[Konflikte und nicht synchrone Dateien](../conflicts.md)**

    ---

    Warum ein Gerät nicht bei 100 % ist

- :material-robot-outline:{ .lg .middle } **[API-Tokens und Assistenten](../assistants.md)**

    ---

    Skripte, Claude Code, MCP

- :material-lifebuoy:{ .lg .middle } **[Fehlersuche](../troubleshooting.md)**

    ---

    Koppeln, Synchronisieren oder Server streikt; Logs · [Referenz](../reference.md)

</div>

## Betreiben { #operate }

<div class="grid cards" markdown>

- :material-update:{ .lg .middle } **[Aktualisieren](../updating.md)**

    ---

    Server und Agents, und wie es zurückgeht

- :material-database-outline:{ .lg .middle } **[Sichern und wiederherstellen](../backup.md)**

    ---

    Ein Befehl; Umzug auf einen anderen Server

- :material-shield-check-outline:{ .lg .middle } **[Sicherheit](../security.md)**

    ---

    Wer was darf · [Anmeldung, Tokens, Koppeln](../access.md)

</div>

## Entwickeln { #develop }

<div class="grid cards" markdown>

- :material-sitemap-outline:{ .lg .middle } **[Architektur](../architecture.md)**

    ---

    Teile, Protokoll, Server, Sync, Agent

- :material-code-tags:{ .lg .middle } **[Entwicklung](../development.md)**

    ---

    Bauen, testen, veröffentlichen

- :material-source-pull:{ .lg .middle } **[Mitwirken](../mitwirken.md)**

    ---

    Fehler melden oder einen Pull Request schicken

</div>

## So funktioniert es in einer Minute { #so-funktioniert-es-in-einer-minute }

```mermaid
flowchart LR
    UI["Weboberfläche<br/>(dein Browser)"] -- HTTPS --> Z
    subgraph Server
        Z["Stellwerk-Server<br/>Weboberfläche, Datenbank,<br/>Soll-Zustand"] -- REST-API --> H["Hub-Syncthing<br/>vollständige Kopie jedes Ordners"]
    end
    subgraph "Jedes Gerät"
        A["stellwerk-agent"] -- REST-API --> S["eigenes Syncthing"]
    end
    A -- "WebSocket (HTTPS)<br/>Soll-Zustand, Status" --> Z
    S -- "Syncthing-Protokoll (TLS)<br/>Dateien" --> H
```

- Der **Stellwerk-Server** speichert, welcher Ordner auf welches Gerät kommt, und macht daraus je Gerät einen *Soll-Zustand*.
- Ein kleiner **Agent** auf jedem Rechner bringt sein eigenes Syncthing mit und richtet es ein, wie der Server es sagt. Android-Handys nutzen stattdessen [Syncthing-Fork](../android.md#android-phone).
- Ein **Hub-Syncthing** auf dem Server ist in jedem Ordner und hält eine vollständige Kopie mit Versionen. So bekommen auch zwei PCs, die nie gleichzeitig laufen, die Änderungen des anderen.
- **Syncthing überträgt die Dateien,** verschlüsselt und direkt zwischen Gerät und Server. Stellwerk fasst deine Dateien nie an, außer wenn du einen Konflikt löst oder eine Version wiederherstellst.

## Stand { #stand }

Stellwerk ist noch vor v1.0. Server, Agent mit Dienst und Windows-Installer, Koppeln mit Code oder im LAN, Matrix, Live-Status, Konflikte, Versionen und Ignorier-Muster funktionieren. Getestet wird gegen ein echtes Syncthing unter Linux, Windows und macOS.

Jedes Release veröffentlicht das Image `tristanteu/stellwerk` und die Agents auf [GitHub](https://github.com/Speicherstadt/stellwerk/releases); die Agents aktualisieren sich auf allen drei Systemen aus der Oberfläche. Siehe die [Roadmap](../architecture.md#roadmap).
