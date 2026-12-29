// docs/ as a website at https://speicherstadt.org/stellwerk/; most of it comes from @speicherstadt/docs
// (Speicherstadt/bausteine). .github/workflows/docs.yml publishes it and adds the demo under /demo/.
import { docsConfig } from "@speicherstadt/docs";
import { defineConfig } from "astro/config";
import { version } from "../web/package.json";
import { footer } from "./src/footer.ts";
import { movedAnchors } from "./src/moved-anchors.ts";
import { nav } from "./src/nav.ts";
import { symbols } from "./src/symbols.ts";
import { DESCRIPTION, LANGUAGES, REPO, SITE, structuredData } from "./src/site.ts";

export default defineConfig(
  docsConfig({
    // With the path /stellwerk/: everything lies below it, the demo too (web/package.json, build:demo)
    site: SITE,
    title: "Stellwerk",
    description: DESCRIPTION,
    languages: LANGUAGES,
    // The blue of the website as it was; as text 5.2:1 on white, 7:1 on the dark background
    accent: { light: "#2563eb", dark: "#60a5fa" },
    version,
    repo: REPO,
    nav,
    movedAnchors,
    symbols,
    footer,
    files: ["*.png", "de/*.png", "assets/icon.svg"],
    pictures: ["screenshot*.png", "de/screenshot*.png"],
    previewImage: "social-preview.png",
    structuredData,
    starlight: { logo: { src: "../docs/assets/icon.svg" } },
  }),
);
