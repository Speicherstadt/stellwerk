import { describe, expect, it } from "vitest";
import type { Conflict } from "../api/types";
import { resolutions } from "./resolve-all";

const conflict = (path: string, part: Partial<Conflict>): Conflict => ({
  path,
  original: "a.txt",
  at: 0,
  deviceId: null,
  size: 1,
  modified: 0,
  originalSize: 1,
  originalModified: 10,
  ...part,
});

describe("resolutions", () => {
  it("keeps the newer version of each file", () => {
    const list = [
      conflict("new", { modified: 20 }),
      conflict("old", { original: "b.txt", modified: 5 }),
    ];
    expect(resolutions(list, "newer")).toEqual([
      { path: "new", keep: "copy" },
      { path: "old", keep: "original" },
    ]);
  });

  it("keeps the newest of several copies of one file, whatever their order", () => {
    const list = [conflict("newest", { modified: 30 }), conflict("newer", { modified: 20 })];
    expect(resolutions(list, "newer")).toEqual([
      { path: "newer", keep: "original" },
      { path: "newest", keep: "copy" },
    ]);
  });

  it("brings a deleted file back rather than losing the only version", () => {
    const deleted = { originalSize: null, originalModified: null };
    const list = [
      conflict("late", { ...deleted, modified: 9 }),
      conflict("early", { ...deleted, modified: 3 }),
    ];
    expect(resolutions(list, "newer")).toEqual([
      { path: "early", keep: "copy" },
      { path: "late", keep: "copy" },
    ]);
    expect(resolutions(list, "original")).toEqual([]);
  });

  it("does the same with all where one side was chosen", () => {
    const list = [conflict("b", { at: 2 }), conflict("a", { at: 1 })];
    expect(resolutions(list, "both").map((r) => `${r.path} ${r.keep}`)).toEqual([
      "a both",
      "b both",
    ]);
  });
});
