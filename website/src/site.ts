/** What several files of the website need: address, repository, languages, descriptions. */

export const SITE = "https://speicherstadt.org/stellwerk";
export const REPO = "https://github.com/Speicherstadt/stellwerk";
export const DESCRIPTION =
  "Keep files up to date on every computer in your business, without a cloud or a file server: a central web UI that manages Syncthing on all your devices. Self-hosted, open source.";
const DESCRIPTION_DE =
  "Dateien auf jedem Rechner im Betrieb aktuell halten, ohne Cloud und Dateiserver: eine zentrale Weboberfläche, die Syncthing auf allen Geräten verwaltet. Selbst gehostet, Open Source.";
export const LANGUAGES = { en: "English", de: "Deutsch" };

const image = `${SITE}/social-preview.png`;

const TEXTS = {
  en: {
    home: `${SITE}/`,
    description: DESCRIPTION,
    subCategory: "File synchronization",
    screenshot: `${SITE}/screenshot.png`,
    help: `${SITE}/overview.html`,
    features: [
      "Central matrix of folders and devices for Syncthing",
      "Pair devices with a one-time code or over mDNS on the LAN",
      "Hub Syncthing on the server with versioning for one year",
      "Live status, activity log and conflict resolution with diff",
      "Agents for Linux, Windows and macOS without administrator rights",
      "API tokens and a built-in MCP server",
    ],
  },
  de: {
    home: `${SITE}/de/`,
    description: DESCRIPTION_DE,
    subCategory: "Dateisynchronisation",
    screenshot: `${SITE}/de/screenshot.png`,
    help: `${SITE}/de/overview.html`,
    features: [
      "Zentrale Matrix aus Ordnern und Geräten für Syncthing",
      "Geräte mit Einmalcode oder per mDNS im LAN koppeln",
      "Hub-Syncthing auf dem Server mit Versionen für ein Jahr",
      "Live-Status, Aktivität und Konfliktlösung mit Zeilenvergleich",
      "Agents für Linux, Windows und macOS ohne Administratorrechte",
      "API-Tokens und ein eingebauter MCP-Server",
    ],
  },
};

const graph = (lang: keyof typeof TEXTS) => {
  const { home, description, subCategory, screenshot, help, features } = TEXTS[lang];
  return {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "WebSite",
        "@id": `${home}#website`,
        name: "Stellwerk",
        url: home,
        inLanguage: lang,
        description,
      },
      {
        "@type": "SoftwareApplication",
        "@id": `${home}#software`,
        name: "Stellwerk",
        url: home,
        description,
        applicationCategory: "UtilitiesApplication",
        applicationSubCategory: subCategory,
        operatingSystem: "Linux, Windows, macOS, Docker, Podman",
        inLanguage: lang,
        isAccessibleForFree: true,
        license: "https://www.gnu.org/licenses/agpl-3.0.html",
        image,
        screenshot,
        downloadUrl: "https://hub.docker.com/r/tristanteu/stellwerk",
        installUrl: `${SITE}/installation.html`,
        softwareHelp: help,
        offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
        featureList: features,
        sameAs: [REPO],
      },
    ],
  };
};

/** Search engines read the start page as a website about a free application (schema.org) */
export const structuredData = { en: graph("en"), de: graph("de") };
