import { describe, expect, it } from "vitest";
import { baseName, defaultPath, isAt, isInHome, placeOf, subfolder } from "./paths";

describe("baseName", () => {
  it("takes the last part with either separator", () => {
    expect(baseName("/home/demo/Pictures")).toBe("Pictures");
    expect(baseName("C:\\Users\\demo\\Holidays 2026")).toBe("Holidays 2026");
    expect(baseName("~/Fotos/")).toBe("Fotos");
    expect(baseName("/")).toBe("");
  });
});

it.each([
  ["/home/deck/Games", "linux", "/home/deck/Games/Hades"],
  ["/", "linux", "/Hades"],
  ["D:\\", "windows", "D:\\Hades"],
  ["D:\\Games", "windows", "D:\\Games\\Hades"],
  ["/home/deck/Games/hades", "linux", undefined],
])("puts the folder below %j on %s", (path, os, expected) => {
  expect(subfolder(path, "Hades", os)).toBe(expected);
});

it.each([
  ["/home/deck/Games/Hades", "/home/deck/Games"],
  ["/home/deck/Games/Hades/", "/home/deck/Games"],
  ["~/Hades", "~"],
  ["/Hades", "/"],
  ["D:\\Hades", "D:\\"],
  ["D:\\Games\\Hades", "D:\\Games"],
  ["/home/deck/Games", "/home/deck/Games"],
  ["", ""],
])("finds the place of the folder at %j", (path, expected) => {
  expect(placeOf(path, "Hades")).toBe(expected);
});

// Der Agent unter Windows: `home.join("Stellwerk/Alt")`, nach einem Umweg über die Liste nur mit `\`.
it.each([
  ["~/Games", "C:\\Users\\demo\\Games"],
  ["~/Stellwerk/Alt", "C:\\Users\\demo\\Stellwerk/Alt"],
  ["~/Stellwerk/Alt", "C:\\Users\\demo\\Stellwerk\\Alt"],
  ["~\\Games", "C:\\Users\\demo\\Games"],
])("knows %s on Windows as %s", (stored, path) => {
  expect(isAt(stored, { path, home: "C:\\Users\\demo" }, "windows")).toBe(true);
});

it("keeps a backslash as part of a name elsewhere", () => {
  expect(isAt("/data/a\\b", { path: "/data/a/b", home: null }, "linux")).toBe(false);
});

// macOS kann Namen zerlegt liefern: `u` und das Trema als zwei Zeichen.
it("knows the folder's name in decomposed Unicode", () => {
  expect(subfolder("/Users/demo/Bu\u0308cher", "B\u00fccher", "macos")).toBeUndefined();
  expect(placeOf("/Users/demo/Bu\u0308cher", "B\u00fccher")).toBe("/Users/demo");
});

// Dieselben Fälle prüft crates/zentrale/src/store/folders_tests.rs.
it.each([
  [" Fotos ", "Fotos"],
  ["a/b:c", "a-b-c"],
  ['Was? "Alles" <neu> | *', "Was- -Alles- -neu- - -"],
  ["Tab\there", "Tab-here"],
  ["Usw...", "Usw"],
  ["v1. ", "v1"],
  [".config", "_.config"],
  ["Library", "_Library"],
  ["appdata", "_appdata"],
  ["Library 2", "Library 2"],
  ["CON", "_CON"],
  ["aux.txt", "_aux.txt"],
  ["lpt1", "_lpt1"],
  ["com¹", "_com¹"],
  ["con .txt", "_con .txt"],
  ["Console", "Console"],
  ["\u{feff}Fotos", "\u{feff}Fotos"],
  ["\u{85}Fotos", "Fotos"],
  ["..", "folder"],
  [" . ", "folder"],
])("shows the default path of %j as the server builds it", (label, name) => {
  expect(defaultPath(label)).toBe(`~/${name}`);
});

it.each([
  ["linux", "~/Fotos", true],
  ["linux", "~/fotos", false],
  ["windows", "~/fotos", true],
  ["macos", "~/FOTOS", true],
  ["linux", "~/Büro", true],
  ["linux", "~/Foto", false],
])("knows on %s whether %s is there already", (os, path, there) => {
  const dirs = ["Fotos", "Bu\u0308ro"].map((name) => ({ name, path: `/home/demo/${name}` }));
  const home = { path: "/home/demo", parent: "/home", dirs, home: "/home/demo", roots: ["/"] };
  expect(isInHome(path, home, os)).toBe(there);
});
