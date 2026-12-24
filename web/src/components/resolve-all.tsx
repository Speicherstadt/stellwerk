import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import type { Conflict, Folder } from "../api/types";
import { api } from "../backend";
import { eventsQuery, statusQuery } from "../backend/queries";
import { errorMessage } from "../lib/errors";
import { byCount } from "../lib/i18n";
import { type Resolution, RULES, type Rule, resolutions } from "../lib/resolve-all";
import { m } from "../paraglide/messages.js";
import { Button } from "./ui/button";
import { Card } from "./ui/card";
import { Select } from "./ui/select";

const ruleLabel = (rule: Rule) =>
  ({
    newer: m.resolve_newer,
    both: m.resolve_both,
    original: m.resolve_original,
    copy: m.resolve_copy,
  })[rule]();

/** Many conflicts of one folder with one decision; the discarded versions stay on the server. */
export function ResolveAll({
  folder,
  conflicts,
}: {
  folder: Folder;
  conflicts: readonly Conflict[];
}) {
  const queryClient = useQueryClient();
  const [rule, setRule] = useState<Rule>("newer");
  const [done, setDone] = useState(0);
  const planned = resolutions(conflicts, rule);
  const resolve = useMutation({
    // One after the other: the order matters for several copies of one file.
    mutationFn: async (list: readonly Resolution[]) => {
      setDone(0);
      for (const { path, keep } of list) {
        await api.resolveConflict(folder.id, path, keep);
        setDone((count) => count + 1);
      }
    },
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: statusQuery.queryKey }),
        queryClient.invalidateQueries({ queryKey: eventsQuery.queryKey }),
      ]),
  });
  const total = resolve.variables?.length ?? 0;
  const start = () => {
    const question = byCount(planned.length, m.resolve_confirm_one, () =>
      m.resolve_confirm_other({ count: planned.length }),
    );
    if (window.confirm(`${question}\n${ruleLabel(rule)}`)) resolve.mutate(planned);
  };
  return (
    <Card aria-label={m.resolve_title()} className="flex flex-wrap items-center gap-3 px-5 py-4">
      <span className="min-w-48 flex-1 text-sm">{m.resolve_text({ count: conflicts.length })}</span>
      <div className="w-64 max-sm:w-full">
        <Select
          aria-label={m.resolve_title()}
          value={rule}
          onValueChange={setRule}
          disabled={resolve.isPending}
          options={RULES.map((value) => ({ value, label: ruleLabel(value) }))}
        />
      </div>
      <Button onClick={start} disabled={resolve.isPending || planned.length === 0}>
        {resolve.isPending ? m.resolve_progress({ done, total }) : m.resolve_all()}
      </Button>
      {resolve.error && (
        <p role="alert" className="w-full text-sm text-danger">
          {errorMessage(resolve.error)}
        </p>
      )}
    </Card>
  );
}
