import type { Nav } from "@speicherstadt/docs";

/**
 * The sidebar: file without .md, then its name, also the title of a page without its own `title:`. A new page in docs/
 * is added here.
 */
export const nav: Nav = [
  ["index", "Start"],
  ["overview", "Documentation"],
  {
    label: "Set up",
    items: [
      ["getting-started", "Getting started"],
      ["installation", "Install the server"],
      ["agent", "Install the agent"],
      ["android", "Android phone"],
      ["hosted", "Hosted or through a partner"],
    ],
  },
  {
    label: "Use",
    items: [
      ["user-guide", "Overview and matrix"],
      ["devices", "Devices and pairing"],
      ["folders", "Folders"],
      ["conflicts", "Conflicts and sync state"],
      ["assistants", "API tokens and assistants"],
      ["on-a-device", "On a device"],
    ],
  },
  {
    label: "Operate",
    items: [
      ["updating", "Update"],
      ["backup", "Back up and restore"],
      ["security", "Security"],
      ["access", "Login, tokens and pairing"],
      ["troubleshooting", "Troubleshooting"],
      ["reference", "Reference"],
    ],
  },
  {
    label: "Development",
    collapsed: true,
    items: [
      ["architecture", "Architecture"],
      ["architecture-server", "Server internals"],
      ["architecture-sync", "Status and conflicts"],
      ["architecture-agent", "Agent and engine"],
      ["development", "Development"],
      ["mitwirken", "Contributing"],
    ],
  },
];
