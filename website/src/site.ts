/** What several files of the website need: address, repository, language, description. */

export const SITE = "https://speicherstadt.org/stellwerk";
export const REPO = "https://github.com/Speicherstadt/stellwerk";
export const DESCRIPTION =
  "Keep files up to date on every computer in your business, without a cloud or a file server: a central web UI that manages Syncthing on all your devices. Self-hosted, open source.";
export const LANGUAGES = { en: "English" };

const image = `${SITE}/social-preview.png`;

/** Search engines read the start page as a website about a free application (schema.org) */
export const structuredData = {
  en: {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "WebSite",
        "@id": `${SITE}/#website`,
        name: "Stellwerk",
        url: `${SITE}/`,
        inLanguage: "en",
        description: DESCRIPTION,
      },
      {
        "@type": "SoftwareApplication",
        "@id": `${SITE}/#software`,
        name: "Stellwerk",
        url: `${SITE}/`,
        description: DESCRIPTION,
        applicationCategory: "UtilitiesApplication",
        applicationSubCategory: "File synchronization",
        operatingSystem: "Linux, Windows, macOS, Docker, Podman",
        inLanguage: "en",
        isAccessibleForFree: true,
        license: "https://www.gnu.org/licenses/agpl-3.0.html",
        image,
        screenshot: `${SITE}/screenshot.png`,
        downloadUrl: "https://hub.docker.com/r/tristanteu/stellwerk",
        installUrl: `${SITE}/installation.html`,
        softwareHelp: `${SITE}/overview.html`,
        offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
        featureList: [
          "Central matrix of folders and devices for Syncthing",
          "Pair devices with a one-time code or over mDNS on the LAN",
          "Hub Syncthing on the server with versioning for one year",
          "Live status, activity log and conflict resolution with diff",
          "Agents for Linux, Windows and macOS without administrator rights",
          "API tokens and a built-in MCP server",
        ],
        sameAs: [REPO],
      },
    ],
  },
};
