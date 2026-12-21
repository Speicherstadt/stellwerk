import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import type { Folder } from "../api/types";
import { api } from "../backend";
import { errorMessage } from "../lib/errors";
import { filterVersions, newest, versionTree } from "../lib/version-tree";
import { m } from "../paraglide/messages.js";
import { Card } from "./ui/card";
import { Entries, type TreeState } from "./versions/version-tree";
import {
  SelectionBar,
  useRestore,
  useSelection,
  VersionsFilter,
  VersionsIntro,
} from "./versions/versions-parts";

/** Bis zu so vielen Dateien sind alle Verzeichnisse offen; darüber klappt man sie selbst auf. */
const OPEN_DIRS_UP_TO = 20;
/** Bis zu so vielen Treffern einer Suche zeigt jede Datei gleich ihre Versionen. */
const OPEN_FILES_UP_TO = 5;

/** Welche Zeilen offen sind: ein Standard je Art, dazu, was man selbst umgeschaltet hat. */
function useOpenRows(mode: string, dirsOpen: boolean, filesOpen: boolean) {
  const [toggled, setToggled] = useState({ mode, keys: new Set<string>() });
  // Ändert sich der Standard (Suche an oder aus), gilt wieder er.
  const keys = toggled.mode === mode ? toggled.keys : new Set<string>();
  const isOpen = (key: string) => (key.startsWith("dir:") ? dirsOpen : filesOpen) !== keys.has(key);
  const toggle = (key: string) => {
    const next = new Set(keys);
    if (!next.delete(key)) next.add(key);
    setToggled({ mode, keys: next });
  };
  return { isOpen, toggle };
}

/** Versionen auf dem Server als Baum; gelöschte Dateien markiert, mehrere auf einmal zurück. */
export function VersionsList({ folder }: { folder: Folder }) {
  const [search, setSearch] = useState("");
  const [onlyDeleted, setOnlyDeleted] = useState(false);
  const selection = useSelection();
  const { restore, done } = useRestore(folder.id, selection.clear);
  const versions = useQuery({
    queryKey: ["versions", folder.id],
    queryFn: () => api.versions(folder.id),
  });
  const all = versions.data ?? [];
  const shown = useMemo(
    () => filterVersions(versions.data ?? [], search, onlyDeleted),
    [versions.data, search, onlyDeleted],
  );
  const tree = useMemo(() => versionTree(shown), [shown]);
  const filtering = search.trim() !== "" || onlyDeleted;
  const rows = useOpenRows(
    filtering ? "filter" : "all",
    filtering || shown.length <= OPEN_DIRS_UP_TO,
    filtering && shown.length <= OPEN_FILES_UP_TO,
  );
  const state: TreeState = { folderId: folder.id, ...selection, ...rows, restore };
  const chosen = all.filter((f) => selection.selected.has(f.path)).flatMap((f) => newest(f) ?? []);

  return (
    <div className="flex flex-col gap-4">
      <VersionsIntro folder={folder} files={all} />
      <VersionsFilter
        search={search}
        onSearch={setSearch}
        onlyDeleted={onlyDeleted}
        onOnlyDeleted={setOnlyDeleted}
      />
      {done && (
        <p className="rounded-md border border-ok-border bg-ok-surface px-3 py-2 text-ok-foreground">
          {done}
        </p>
      )}
      {versions.error && <p className="text-sm text-danger">{errorMessage(versions.error)}</p>}
      {versions.data && shown.length === 0 && (
        <p className="text-muted-foreground">
          {filtering ? m.versions_none_search() : m.versions_none()}
        </p>
      )}
      {shown.length > 0 && (
        <Card className="px-3 py-2">
          <Entries dir={tree} state={state} root />
        </Card>
      )}
      {chosen.length > 0 && (
        <SelectionBar chosen={chosen} onClear={selection.clear} restore={restore} />
      )}
    </div>
  );
}
