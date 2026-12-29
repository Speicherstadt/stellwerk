---
title: "Syncthing-Weboberfläche, selbst gehostet"
description: >-
  Stellwerk verwaltet Syncthing zentral auf deinem eigenen Server: Geräte einmal koppeln, Ordner
  verteilen, Konflikte lösen, Versionen wiederherstellen.
image: social-preview.png
hide:
  - navigation
  - toc
---

<!-- Die deutsche Fassung von ../index.md: gleiche Anker, Bilder aus diesem Ordner (development.md).
     Seiten, die es nur auf Englisch gibt, sind mit ../ verlinkt. -->

<div class="showcase-hero" markdown>

<p class="showcase-kicker">Zentrale Weboberfläche für Syncthing, selbst gehostet</p>

# Alle Ordner. Alle Geräte. Ein Ort. { #all-folders-all-devices-one-place }

<p class="showcase-claim">Projektordner, Vorlagen und Pläne im Büro und auf dem Laptop auf der
Baustelle – auf jedem Rechner aktuell, ohne Cloud-Abo, ohne Dateiserver und ohne auf jedem PC auf
„Annehmen“ zu klicken.</p>

<a href="../demo/" class="md-button md-button--primary">Demo ausprobieren</a> [Rundgang starten](#rundgang){ .md-button } [Installation](../installation.md){ .md-button } [Dokumentation](overview.md){ .md-button }

<p class="showcase-hinweis">Stellwerk ist noch in der Beta: <a href="../backup.html#sichern-und-wiederherstellen">Mach vor jedem Update ein Backup</a>. Die ausführliche Doku gibt es nur auf Englisch.</p>

</div>

<div class="showcase-shot showcase-shot--hero" markdown>
<a href="../demo/">
![Übersicht in Stellwerk: eine Matrix aus Ordnern und Geräten mit der Spalte des Servers und Live-Status](../de/screenshot.png#only-light){ width="1440" height="1608" }
![Übersicht in Stellwerk im dunklen Modus: eine Matrix aus Ordnern und Geräten mit der Spalte des Servers und Live-Status](../de/screenshot-dark.png#only-dark){ width="1440" height="1608" }
</a>
</div>

<div class="showcase-feature" id="rundgang" markdown>
<div markdown>
<span class="showcase-kicker">Matrix · Ordner und Pfade</span>

## Einmal festlegen, wer welchen Ordner bekommt { #einmal-festlegen-wer-welchen-ordner-bekommt }

Ein Menü je Zelle für beide Richtungen, nur senden, nur empfangen oder aus. Den Pfad auf einem
Gerät wählst du, indem du dich durch seine Verzeichnisse klickst. Änderungen sammeln sich in einem
Entwurf und gehen als eine nummerierte Revision an alle Geräte.

[Die Matrix](../user-guide.md#the-matrix) · [Seite eines Ordners](../folders.md#folder-page)
</div>
<div class="showcase-shot" markdown>
![Seite eines Ordners mit Modus und Pfad des Ordners auf jedem Gerät](../de/screenshot-folder.png){ width="1440" height="960" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Gerät koppeln</span>

## Ein Befehl pro Gerät. Fertig. { #ein-befehl-pro-gerat-fertig }

Einen Einmalcode erzeugen und den angezeigten Befehl unter Linux, Windows oder macOS ausführen –
oder das Gerät im lokalen Netz ohne Code per mDNS freigeben. Der Agent läuft als normaler
Benutzer, bringt sein eigenes Syncthing mit und fasst eines, das du schon nutzt, nie an.

[Gerät koppeln](../devices.md#pair-device) · [Erste Schritte](../getting-started.md)
</div>
<div class="showcase-shot" markdown>
![Dialog „Gerät koppeln“ mit dem Befehl für den Agent und einem Einmalcode, wartet auf das neue Gerät](../de/screenshot-pairing.png){ width="1440" height="960" loading="lazy" }
</div>
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Server als Hub · Live-Status</span>

## Kein Stillstand, wenn ein PC aus ist { #kein-stillstand-wenn-ein-pc-aus-ist }

Der Server ist Mitglied jedes Ordners und hält eine vollständige Kopie mit Versionen für ein Jahr.
Ist ein Laptop unterwegs ausgeschaltet, wartet seine Revision – sobald er wieder online ist, holt
er Änderungen und Konfiguration selbst nach.

[Geräte](../devices.md#gerate) · [Architektur](../architecture.md)
</div>
<div class="showcase-shot" markdown>
![Geräteliste mit Geräten online und offline, den Ordnern jedes Geräts und der Version des Agents](../de/screenshot-devices.png){ width="1440" height="1375" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Konflikte und Versionen</span>

## Konflikte lösen, ohne Dateien zu verlieren { #konflikte-losen-ohne-dateien-zu-verlieren }

Haben zwei Rechner dieselbe Datei geändert, bevor sie voneinander wussten, hebt der Server beide
Fassungen auf. Du siehst die Unterschiede Zeile für Zeile nebeneinander und entscheidest, welche
bleibt – oder behältst beide. Ältere Versionen lassen sich jederzeit wiederherstellen.

[Konflikte](../conflicts.md#conflicts) · [Ordner und Versionen](../folders.md#versions)
</div>
<div class="showcase-shot" markdown>
![Ein Syncthing-Konflikt nebeneinander mit Unterschieden Zeile für Zeile und der Wahl, eine oder beide Fassungen zu behalten](../de/screenshot-conflict.png){ width="1440" height="960" loading="lazy" }
</div>
</div>

<div class="showcase-center" markdown>

## Für wen ist das? { #fur-wen }

</div>

<div class="showcase-cards" markdown>
<div markdown>
**🏗️ Kleine Betriebe und Teams**

Projektordner, Pläne und Vorlagen im Büro und auf dem Laptop unterwegs – ohne Cloud-Abo und ohne
Dateiserver mit VPN.
</div>
<div markdown>
**🖥️ Alle, die mehrere Rechner verwalten**

Einmal auf dem Server festlegen, welcher PC welchen Ordner bekommt – ohne auf jedem einzelnen
Gerät auf „Annehmen“ zu klicken.
</div>
<div markdown>
**🔒 Eigener Server, normale Dateien**

Syncthing überträgt direkt und verschlüsselt. Die Dateien bleiben auf jedem Gerät normale Ordner,
ohne eigenes Speicherformat.
</div>
<div markdown>
**🤖 Automatisierung und MCP**

API-Tokens für Skripte und ein eingebauter
[MCP-Server](../assistants.md#claude-code-and-other-assistants-mcp), damit Assistenten wie Claude
Code Ordner suchen und anlegen können.
</div>
</div>

<div class="showcase-center" markdown>

## In drei Schritten installiert { #in-drei-schritten-installiert }

</div>

<div class="showcase-cards" markdown>
<div markdown>
**1. Container starten**

`compose.yaml` auf einem Linux-Server mit Docker oder Podman anlegen und starten.
</div>
<div markdown>
**2. Passwort setzen**

Einmal `stellwerk set-password` ausführen und die Weboberfläche im Browser öffnen.
</div>
<div markdown>
**3. Geräte koppeln**

In der Oberfläche auf **Gerät koppeln** klicken und den Befehl auf jedem Rechner ausführen.
</div>
</div>

```yaml
services:
  stellwerk:
    image: tristanteu/stellwerk:latest
    restart: unless-stopped
    ports: ["8080:8080", "22001:22001"]
    environment:
      STELLWERK_HUB_ADDRESS: tcp://nas.local:22001
    volumes: ["stellwerk:/data"]
volumes:
  stellwerk:
```

<p class="showcase-hinweis">Reverse Proxy mit HTTPS, Podman Quadlet, Backups und Updates stehen in der
<a href="../installation.html">Installationsanleitung</a> (Englisch); kein eigener Server? Siehe
<a href="hosted.html">Gehostet oder mit Partner</a>.</p>

<div class="showcase-hero" markdown>

## Deine Dateien. <span class="showcase-accent">Dein Server.</span> { #deine-dateien-dein-server }

<p class="showcase-claim">Open Source unter AGPL-3.0, kostenlos. Du brauchst nur einen Server.</p>

<a href="../demo/" class="md-button md-button--primary">Demo ausprobieren</a> [Installation](../installation.md){ .md-button } [Dokumentation](overview.md){ .md-button } [Quellcode auf GitHub](https://github.com/Speicherstadt/stellwerk){ .md-button }

</div>
