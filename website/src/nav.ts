import type { Nav } from "@speicherstadt/docs";

/**
 * The sidebar: file without .md, then its English and German name, also the title of a page without its own `title:`.
 * A new page in docs/ is added here.
 */
export const nav: Nav = [
  ["index", "Start", "Start"],
  ["overview", "Documentation", "Übersicht"],
  {
    label: ["Set up", "Einrichten"],
    items: [
      ["getting-started", "Getting started", "Erste Schritte"],
      ["installation", "Install the server", "Server installieren"],
      ["agent", "Install the agent", "Agent installieren"],
      ["android", "Android phone", "Android-Handy"],
      ["hosted", "Hosted or through a partner", "Gehostet oder mit Partner"],
    ],
  },
  {
    label: ["Use", "Benutzen"],
    items: [
      ["user-guide", "Overview and matrix", "Übersicht und Matrix"],
      ["devices", "Devices and pairing", "Geräte und Koppeln"],
      ["folders", "Folders", "Ordner"],
      ["conflicts", "Conflicts and sync state", "Konflikte und Sync-Stand"],
      ["assistants", "API tokens and assistants", "API-Tokens und Assistenten"],
      ["on-a-device", "On a device", "Am Gerät"],
    ],
  },
  {
    label: ["Operate", "Betreiben"],
    items: [
      ["updating", "Update", "Aktualisieren"],
      ["backup", "Back up and restore", "Sichern und wiederherstellen"],
      ["security", "Security", "Sicherheit"],
      ["access", "Login, tokens and pairing", "Anmeldung, Tokens, Koppeln"],
      ["troubleshooting", "Troubleshooting", "Fehlersuche"],
      ["reference", "Reference", "Referenz"],
    ],
  },
  {
    label: ["Development", "Entwicklung"],
    collapsed: true,
    items: [
      ["architecture", "Architecture", "Architektur"],
      ["architecture-server", "Server internals", "Server im Detail"],
      ["architecture-sync", "Status and conflicts", "Status und Konflikte"],
      ["architecture-agent", "Agent and engine", "Agent und Engine"],
      ["development", "Development", "Entwicklung"],
      ["mitwirken", "Contributing", "Mitwirken"],
    ],
  },
];
