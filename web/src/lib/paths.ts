import type { Directory } from "../api/types";

/** The last part of a path on any system: `C:\Users\demo\Fotos` and `~/Fotos/` give `Fotos`. */
export function baseName(path: string): string {
  return path.split(/[/\\]/).filter(Boolean).at(-1) ?? "";
}

/** macOS kann Umlaute als zwei Zeichen liefern; zum Vergleichen beide Seiten gleich schreiben. */
const composed = (name: string): string => name.normalize("NFC");

/**
 * `name` unter dem Verzeichnis `path`, wie das System des Geräts es schreibt. Nichts, wenn `path`
 * schon so heißt; ohne Groß und Klein, denn wer `fotos` für „Fotos“ wählt, meint dieses Verzeichnis.
 */
export function subfolder(path: string, name: string, os: string): string | undefined {
  if (composed(baseName(path)).toLowerCase() === composed(name).toLowerCase()) return undefined;
  const separator = os === "windows" ? "\\" : "/";
  return `${path}${path.endsWith(separator) ? "" : separator}${name}`;
}

/**
 * Ob der eingetragene Pfad `stored`, auch mit `~` oder Trenner am Ende, das gezeigte Verzeichnis
 * ist. Nur unter Windows trennen `/` und `\` beide; sonst gehört `\` zum Namen.
 */
export function isAt(
  stored: string,
  shown: { path: string; home: string | null },
  os: string,
): boolean {
  const written = (path: string) =>
    (os === "windows" ? path.replaceAll("\\", "/") : path).replace(/\/+$/, "");
  const home = written(shown.home ?? "~");
  return written(stored).replace(/^~(?=\/|$)/, () => home) === written(shown.path);
}

/** Wo der Unterordner `name` liegt, wenn `path` auf ihn zeigt, sonst `path` selbst. */
export function placeOf(path: string, name: string): string {
  const own = baseName(path);
  if (composed(own) !== composed(name)) return path;
  const parent = path.replace(/[/\\]+$/, "").slice(0, -own.length);
  // Ohne Trenner am Ende, außer an einer Wurzel: `/` und `D:\`.
  return parent.replace(/(?<=[^:/\\])[/\\]+$/, "");
}

/** Namen von Geräten unter Windows, auch mit Endung. */
const RESERVED = /^(con|prn|aux|nul|(com|lpt)[1-9¹²³])\p{White_Space}*(\.|$)/iu;

/** Der Name des Ordners als Verzeichnis, auf jedem System erlaubt. */
export function directoryName(label: string): string {
  const name = label
    // Wie `trim` in Rust; das von JavaScript hält andere Zeichen für Leerraum.
    .replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "")
    .replace(/[/\\:*?"<>|\p{Cc}]/gu, "-")
    .replace(/[.\p{White_Space}]+$/u, "");
  if (name === "") return "folder";
  return `${RESERVED.test(name) ? "_" : ""}${name}`;
}

/** Verstecktes im Home-Verzeichnis, auch `~/Library` (macOS) und `~/AppData` (Windows). */
const HIDDEN = /^(\.|(library|appdata)$)/i;

/** Der Pfad, den der Server ohne Angabe nimmt, nie ein verstecktes Verzeichnis; wie `default_path` in
 * store/folders.rs. */
export function defaultPath(label: string): string {
  const name = directoryName(label);
  return `~/${HIDDEN.test(name) ? "_" : ""}${name}`;
}

/** Ob `path`, direkt im Home-Verzeichnis `home`, auf dem Gerät schon ein Verzeichnis ist. */
export function isInHome(path: string, home: Directory, os: string): boolean {
  // Windows und macOS unterscheiden Groß und Klein nicht.
  const written = (name: string) =>
    os === "linux" ? composed(name) : composed(name).toLowerCase();
  return home.dirs.some((dir) => `~/${written(dir.name)}` === written(path));
}
