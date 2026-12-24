import type { Conflict, Keep } from "../api/types";

/** What to do with every conflict of a folder at once. */
export type Rule = "newer" | "both" | "original" | "copy";
export const RULES: readonly Rule[] = ["newer", "both", "original", "copy"];

export type Resolution = { path: string; keep: Keep };

/**
 * The single resolutions a rule comes to, in the order to run them. Where the file itself was
 * deleted, „newer“ keeps the copy, as nothing says when it went, and „original“ leaves the conflict
 * open: there is no current version to keep.
 */
export function resolutions(conflicts: readonly Conflict[], rule: Rule): Resolution[] {
  if (rule === "newer") {
    return [...new Set(conflicts.map((c) => c.original))].flatMap((original) =>
      keepNewest(conflicts.filter((c) => c.original === original)),
    );
  }
  return conflicts
    .filter((c) => rule !== "original" || c.originalSize !== null)
    .sort((a, b) => a.at - b.at)
    .map(({ path }) => ({ path, keep: rule }));
}

/** One file with its copies: the older ones go first, so that the newest is compared to nothing gone. */
function keepNewest(copies: readonly Conflict[]): Resolution[] {
  const byAge = [...copies].sort((a, b) => a.modified - b.modified);
  const newest = byAge.at(-1);
  const current = copies[0]?.originalModified ?? null;
  // Without the file itself, the copies before the newest have nothing to go under.
  const older = byAge.slice(0, -1).map(({ path }) => ({
    path,
    keep: current === null ? ("copy" as const) : ("original" as const),
  }));
  if (!newest) return [];
  const wins = current === null || newest.modified > current;
  return [...older, { path: newest.path, keep: wins ? "copy" : "original" }];
}
