/**
 * Checks the built website; what is checked is in @speicherstadt/docs/check: links and anchors, the data for search
 * engines, noindex only on 404, Markdown left as text, the date under every page, no fonts from elsewhere. Here are the
 * rules only Stellwerk has.
 */
import { join } from "node:path";
import { runCheck } from "@speicherstadt/docs/check";
import { LANGUAGES, SITE } from "../src/site.ts";

await runCheck(join(import.meta.dirname, "../dist"), {
  site: SITE,
  languages: Object.keys(LANGUAGES),
  // .github/workflows/docs.yml adds the demo only after the build
  later: ["/demo/"],
  everywhere: ["teufel-it.de/de/impressum/", "speicherstadt.org/datenschutz/"],
  required: [
    ["index.html", "application/ld+json"],
    ["de/index.html", "application/ld+json"],
    // Die deutsche Startseite zeigt die deutsche Oberfläche
    ["de/index.html", `data-original="/de/screenshot.png"`],
    ["de/overview.html", `hreflang="en" href="${SITE}/overview.html"`],
    ["de/hosted.html", `hreflang="en" href="${SITE}/hosted.html"`],
  ],
});
