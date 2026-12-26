import { describe, expect, it } from "vitest";
import type { Device, Why, WhyItem } from "../api/types";
import { explain, explainCopy } from "./why-explain";

const deck = { id: "steamdeck", name: "steamdeck", online: true, managed: true } as Device;
const pc = { ...deck, id: "workbench", name: "workbench" };
const version = {
  size: 1,
  modified: 1_800_000_000,
  deleted: false,
  changedBy: { kind: "device" as const, id: "workbench" },
};
const why = { source: "device", mode: "receiveOnly", canRevert: true } as Why;

const said = (patch: Partial<WhyItem>, on: { why?: Partial<Why>; device?: Partial<Device> } = {}) =>
  explain(
    {
      path: "a",
      reason: "failed",
      category: "problem",
      device: null,
      server: version,
      newer: null,
      ...patch,
    },
    { ...why, ...on.why },
    { ...deck, ...on.device },
    [deck, pc],
  );
const failed = (message: string) => said({ failure: "other", message });

describe("a file that failed", () => {
  it("says what is wrong and what helps, for the usual errors on every system", () => {
    for (const message of [
      "file is being used by another process",
      "The process cannot access the file because it is being used by another process.",
      "finishing: replacing file: rename a b: device or resource busy",
    ]) {
      const { problem, advice } = failed(message);
      expect(problem).toBe("Die Datei ist auf steamdeck gerade in einem Programm geöffnet.");
      expect(advice).toMatch(/^Schließ auf steamdeck das Programm/);
    }
    expect(failed("mkdir x: read-only file system").problem).toMatch(/lässt sich nur lesen/);
    expect(failed("open x: file name too long").problem).toMatch(/zu lang/);
    expect(failed("open x: filename is invalid: contains Windows reserved character").problem).toBe(
      "steamdeck erlaubt diesen Dateinamen nicht.",
    );
    expect(failed("pull: no connected device has the required version of this file").problem).toBe(
      "Kein verbundenes Gerät hat gerade diesen Stand der Datei.",
    );
    expect(said({ failure: "noSpace" }).problem).toMatch(/kein Speicherplatz/);
  });

  it("speaks of deleting when that failed", () => {
    const gone = { server: { ...version, deleted: true } };
    expect(said({ failure: "noPermission" }).problem).toMatch(/^steamdeck darf .* nicht speichern/);
    expect(said({ failure: "noPermission", ...gone }).problem).toMatch(/nicht löschen/);
    expect(said({ failure: "other", message: "new", ...gone }).problem).toBe(
      "steamdeck konnte die Datei nicht löschen.",
    );
  });

  it("keeps the words of an error it does not know", () => {
    expect(failed("something new")).toEqual({
      problem: "steamdeck konnte die Datei nicht speichern.",
      advice: expect.stringContaining("sagt die Meldung unten"),
      message: "something new",
    });
  });
});

describe("a change of the device's own", () => {
  it("says which version is newer and what each choice does", () => {
    expect(said({ reason: "keptLocal", newer: "device" }).advice).toMatch(/steamdeck ist neuer/);
    expect(said({ reason: "keptLocal", newer: "server" }).advice).toMatch(/dem Server ist neuer/);
    expect(said({ reason: "keptLocal", newer: "same" }).advice).toMatch(/^Entscheide/);
    expect(said({ reason: "localDeleted" }).advice).toMatch(/überall weg/);
    expect(said({ reason: "localOnly" }).advice).toMatch(/auf steamdeck entfernt/);
  });

  it("advises only what the page offers right now", () => {
    const own = { reason: "keptLocal", newer: "server" } as const;
    expect(said(own, { why: { canRevert: false } }).advice).toMatch(/sobald steamdeck online ist/);
    expect(said(own, { why: { mode: "sendReceive" } }).advice).toMatch(/^Nichts/);
  });
});

describe("a file on its way", () => {
  it("needs nobody, unless the device is off", () => {
    for (const reason of ["transferring", "waiting", "deletePending", "updating"] as const) {
      expect(said({ reason }).advice).toBe("Nichts, es geht von selbst weiter.");
      expect(said({ reason }, { device: { online: false } }).advice).toMatch(/^Schalte steamdeck/);
    }
    expect(said({ reason: "deletePending" }).problem).toMatch(/^workbench hat die Datei gelöscht/);
  });
});

it("names the file a conflict copy belongs to, and where to compare", () => {
  const copy = {
    path: "a/n.sync-conflict-1.md",
    original: "a/n.md",
    size: 1,
    modified: 1,
    changedBy: null,
  };
  expect(explainCopy(copy, true, deck).problem).toContain("„n.md“ gleichzeitig geändert");
  expect(explainCopy(copy, true, deck).advice).toMatch(/^Vergleich beide/);
  expect(explainCopy(copy, false, deck).advice).toContain("auf steamdeck mit „n.md“");
});
