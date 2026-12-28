import type { Footer } from "@speicherstadt/docs";
import { REPO } from "./site.ts";

export const footer: Footer = {
  claim: "Central web UI for Syncthing, self-hosted.",
  columns: [
    {
      title: "Project",
      links: [
        { label: "Source code on GitHub", href: REPO },
        { label: "Image on Docker Hub", href: "https://hub.docker.com/r/tristanteu/stellwerk" },
      ],
    },
  ],
  legal: {
    text: "License AGPL-3.0 · © Tristan Teufel and contributors",
    links: [
      { label: "Legal notice (Impressum)", href: "https://teufel-it.de/de/impressum/" },
      { label: "Privacy policy (Datenschutz)", href: "https://speicherstadt.org/datenschutz/" },
    ],
    note: "Stellwerk is not affiliated with the Syncthing Foundation.",
  },
};
