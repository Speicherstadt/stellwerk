import type { Footer } from "@speicherstadt/docs";
import { REPO } from "./site.ts";

export const footer: Footer = {
  claim: {
    en: "Central web UI for Syncthing, self-hosted.",
    de: "Zentrale Weboberfläche für Syncthing, selbst gehostet.",
  },
  columns: [
    {
      title: { en: "Project", de: "Projekt" },
      links: [
        { label: { en: "Source code on GitHub", de: "Quellcode auf GitHub" }, href: REPO },
        {
          label: { en: "Image on Docker Hub", de: "Image auf Docker Hub" },
          href: "https://hub.docker.com/r/tristanteu/stellwerk",
        },
      ],
    },
  ],
  legal: {
    text: {
      en: "License AGPL-3.0 · © Tristan Teufel and contributors",
      de: "Lizenz AGPL-3.0 · © Tristan Teufel und Mitwirkende",
    },
    links: [
      {
        label: { en: "Legal notice (Impressum)", de: "Impressum" },
        href: "https://teufel-it.de/de/impressum/",
      },
      {
        label: { en: "Privacy policy (Datenschutz)", de: "Datenschutz" },
        href: "https://speicherstadt.org/datenschutz/",
      },
    ],
    note: {
      en: "Stellwerk is not affiliated with the Syncthing Foundation.",
      de: "Stellwerk steht in keiner Verbindung zur Syncthing Foundation.",
    },
  },
};
