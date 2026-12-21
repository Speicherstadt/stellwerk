import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { Check, Database } from "lucide-react";
import { useState } from "react";
import type { Device, Folder, Live, Overview } from "../api/types";
import { api } from "../backend";
import { refresh } from "../backend/queries";
import { errorMessage } from "../lib/errors";
import { deviceStatus, nowSeconds } from "../lib/format";
import { byCount } from "../lib/i18n";
import { folderBadge, folderSize, holders } from "../lib/live";
import {
  type CellMode,
  cycleCell,
  type Draft,
  type DraftPaths,
  draftChanges,
  matrixDevices,
  modeLabel,
  newShares,
  offlineChanges,
  setCell,
} from "../lib/matrix";
import { cn } from "../lib/utils";
import { m } from "../paraglide/messages.js";
import { DeviceIcon, StatusDot } from "./device-icon";
import { MatrixCards } from "./matrix-cards";
import { CELL_STYLE, MatrixCell, ModeIcon } from "./matrix-cell";
import { NewSharePaths } from "./new-share-paths";
import { Button } from "./ui/button";
import { Badge, Card } from "./ui/card";
import { WhyDialog } from "./why-dialog";

export function Legend() {
  return (
    <div className="flex flex-wrap gap-3 text-xs text-zinc-700 dark:text-zinc-300">
      {(["sendReceive", "sendOnly", "receiveOnly", "off"] as const).map((mode) => (
        <span key={mode} className="inline-flex items-center gap-1.5">
          <span
            className={cn(
              "grid size-[22px] place-items-center rounded-[5px] border",
              CELL_STYLE[mode],
            )}
          >
            <ModeIcon mode={mode} />
          </span>
          {mode === "sendOnly"
            ? m.mode_legend_send()
            : mode === "receiveOnly"
              ? m.mode_legend_receive()
              : modeLabel(mode)}
        </span>
      ))}
    </div>
  );
}

/** Folders × devices. Clicks collect in a draft; "Anwenden" sends it as one revision. */
export function Matrix({ overview, live }: { overview: Overview; live: Live | undefined }) {
  const [draft, setDraft] = useState<Draft>(new Map());
  const [paths, setPaths] = useState<DraftPaths>({});
  const [toast, setToast] = useState("");
  const queryClient = useQueryClient();
  const devices = matrixDevices(overview);
  const changes = draftChanges(overview, draft, paths);
  const added = newShares(overview, draft);
  const discard = () => {
    setDraft(new Map());
    setPaths({});
  };
  const offline = offlineChanges(overview, draft);

  const apply = useMutation({
    mutationFn: () => api.applyShares(changes),
    onSuccess: async () => {
      setToast(
        offline > 0
          ? byCount(
              offline,
              () => m.matrix_applied_waiting_one({ now: changes.length - offline }),
              () =>
                m.matrix_applied_waiting_other({ now: changes.length - offline, waiting: offline }),
            )
          : m.matrix_applied_all(),
      );
      await refresh(queryClient);
      discard();
    },
  });
  const cycle = (folderId: string, deviceId: string) => {
    setToast("");
    setDraft(cycleCell(overview, draft, folderId, deviceId));
  };
  const set = (folderId: string, deviceId: string, mode: CellMode) => {
    setToast("");
    setDraft(setCell(overview, draft, folderId, deviceId, mode));
  };
  const [asked, setAsked] = useState<{ folderId: string; deviceId: string }>();
  const why = (folderId: string, deviceId: string) => setAsked({ folderId, deviceId });

  return (
    <Card aria-labelledby="matrix-title" className="overflow-hidden">
      <div className="flex flex-wrap items-start justify-between gap-3 border-b border-border px-5 py-4">
        <div className="flex flex-col gap-1">
          <h2 id="matrix-title" className="text-base font-semibold">
            {m.matrix_title()}
          </h2>
          <p className="text-[13px] text-muted-foreground">
            <span className="sm:hidden">{m.matrix_hint_list()}</span>
            <span className="max-sm:hidden">{m.matrix_hint()}</span>
          </p>
        </div>
        <Legend />
      </div>

      {changes.length > 0 && (
        <DraftBar
          changes={changes.length}
          offline={offline}
          onDiscard={discard}
          onApply={() => apply.mutate()}
          applying={apply.isPending}
        />
      )}
      {added.length > 0 && (
        <NewSharePaths
          shares={added}
          folders={overview.folders}
          devices={devices}
          paths={paths}
          onChange={(key, path) => setPaths((current) => ({ ...current, [key]: path }))}
        />
      )}
      {apply.error && (
        <p className="border-b border-border bg-danger-surface px-5 py-3 text-danger">
          {errorMessage(apply.error)}
        </p>
      )}
      {toast && changes.length === 0 && (
        <div className="flex items-center gap-2.5 border-b border-ok-border bg-ok-surface px-5 py-3 text-ok-foreground">
          <Check className="size-4" strokeWidth={2.4} aria-hidden="true" />
          <span>{toast}</span>
        </div>
      )}

      {overview.folders.length === 0 ? (
        <p className="px-5 py-10 text-center text-muted-foreground">{m.matrix_no_folders()}</p>
      ) : (
        <>
          <div className="sm:hidden">
            <MatrixCards
              overview={overview}
              live={live}
              devices={devices}
              draft={draft}
              onSet={set}
              onWhy={why}
            />
          </div>
          <MatrixTable
            overview={overview}
            live={live}
            devices={devices}
            draft={draft}
            onCycle={cycle}
            onWhy={why}
          />
        </>
      )}
      {/* Room for the bar fixed at the bottom on a phone, so it covers nothing. */}
      {changes.length > 0 && <div className="h-32 sm:hidden" />}
      <div className="flex items-center gap-2 bg-subtle px-5 py-3 text-xs text-muted-foreground">
        <Database className="size-3.5" aria-hidden="true" />
        {m.matrix_footer()}
      </div>
      <AskedWhy overview={overview} live={live} asked={asked} onClose={() => setAsked(undefined)} />
    </Card>
  );
}

/** The matrix as a table, from a small tablet on. */
function MatrixTable({
  overview,
  live,
  devices,
  draft,
  onCycle,
  onWhy,
}: {
  overview: Overview;
  live: Live | undefined;
  devices: readonly Device[];
  draft: Draft;
  onCycle: (folderId: string, deviceId: string) => void;
  onWhy: (folderId: string, deviceId: string) => void;
}) {
  // The folder column stays while the devices scroll sideways, as on a phone held sideways;
  // the shadow on its edge says there is more.
  return (
    <div className="hidden overflow-x-auto sm:block">
      <table className="w-full min-w-fit border-collapse text-left" aria-label={m.matrix_label()}>
        <colgroup>
          <col className="min-w-[220px]" />
          <col className="w-[136px] min-w-[136px]" />
          {devices.map((device) => (
            <col key={device.id} className="w-[136px] min-w-[136px]" />
          ))}
        </colgroup>
        <MatrixHead devices={devices} />
        <tbody>
          {overview.folders.map((folder) => (
            <FolderRow
              key={folder.id}
              overview={overview}
              live={live}
              folder={folder}
              devices={devices}
              draft={draft}
              onCycle={onCycle}
              onWhy={onWhy}
            />
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** "Why not 100 %?" for the cell whose label was clicked, if any. */
function AskedWhy({
  overview,
  live,
  asked,
  onClose,
}: {
  overview: Overview;
  live: Live | undefined;
  asked: { folderId: string; deviceId: string } | undefined;
  onClose: () => void;
}) {
  const folder = overview.folders.find((f) => f.id === asked?.folderId);
  const device = overview.devices.find((d) => d.id === asked?.deviceId);
  if (!folder || !device) return null;
  return (
    <WhyDialog
      folder={folder}
      device={device}
      devices={overview.devices}
      live={live}
      open
      onOpenChange={(open) => !open && onClose()}
    />
  );
}

/** "2 unsaved changes. …" with Discard and Apply. */
function DraftBar({
  changes,
  offline,
  onDiscard,
  onApply,
  applying,
}: {
  changes: number;
  offline: number;
  onDiscard: () => void;
  onApply: () => void;
  applying: boolean;
}) {
  return (
    // On a phone fixed at the bottom: the changed cell may be far down the list.
    <div className="flex flex-wrap items-center justify-between gap-3 border-b border-info-border bg-info px-5 py-3 text-info-foreground max-sm:fixed max-sm:inset-x-0 max-sm:bottom-0 max-sm:z-30 max-sm:border-t max-sm:pb-[max(0.75rem,env(safe-area-inset-bottom))] max-sm:shadow-[0_-4px_12px_rgb(0_0_0/0.12)]">
      <div className="flex items-center gap-2.5">
        <span className="size-2 rounded-full bg-info-accent" />
        <span>
          <strong className="font-semibold">
            {byCount(changes, m.matrix_unsaved_one, () =>
              m.matrix_unsaved_other({ count: changes }),
            )}
          </strong>{" "}
          {offline === 0
            ? m.matrix_applies_now()
            : byCount(offline, m.matrix_offline_one, () =>
                m.matrix_offline_other({ count: offline }),
              )}
        </span>
      </div>
      <div className="flex gap-2">
        <Button variant="outline" size="sm" onClick={onDiscard}>
          {m.matrix_discard()}
        </Button>
        <Button size="sm" onClick={onApply} disabled={applying}>
          {m.matrix_apply()}
        </Button>
      </div>
    </div>
  );
}

/** The folder column, fixed while the devices scroll under it. */
const STICKY =
  "sticky left-0 z-10 shadow-[inset_-1px_0_0_var(--border),6px_0_8px_-6px_rgb(0_0_0/0.18)]";

function MatrixHead({ devices }: { devices: readonly Device[] }) {
  const now = nowSeconds();
  return (
    <thead className="border-b border-border bg-subtle">
      <tr>
        <th
          scope="col"
          className={cn(
            STICKY,
            "bg-subtle px-5 py-3 align-bottom text-xs font-medium text-muted-foreground",
          )}
        >
          {m.matrix_folder_column()}
        </th>
        <th scope="col" className="border-l border-muted px-2.5 py-3 font-normal">
          <div className="flex items-center gap-1.5 font-medium">
            <Database className="size-3.5" aria-hidden="true" />
            <span className="font-mono text-[13px]">{m.server()}</span>
          </div>
          <div className="flex items-center gap-1.5 text-xs whitespace-nowrap text-muted-foreground">
            <StatusDot online />
            {m.matrix_hub_status()}
          </div>
        </th>
        {devices.map((device) => (
          <th key={device.id} scope="col" className="border-l border-muted px-2.5 py-3 font-normal">
            <div className="flex items-center gap-1.5 font-medium">
              <DeviceIcon kind={device.kind} />
              <span className="truncate font-mono text-[13px]">{device.name}</span>
            </div>
            <div className="flex items-center gap-1.5 text-xs whitespace-nowrap text-muted-foreground">
              <StatusDot online={device.online} />
              {deviceStatus(device, now)}
            </div>
          </th>
        ))}
      </tr>
    </thead>
  );
}

function FolderRow({
  overview,
  live,
  folder,
  devices,
  draft,
  onCycle,
  onWhy,
}: {
  overview: Overview;
  live: Live | undefined;
  folder: Folder;
  devices: readonly Device[];
  draft: Draft;
  onCycle: (folderId: string, deviceId: string) => void;
  onWhy: (folderId: string, deviceId: string) => void;
}) {
  const holderCount = holders(overview, folder.id).length;
  const badge = folderBadge(overview, live, folder.id);
  return (
    <tr className="group border-b border-muted hover:bg-subtle">
      <th
        scope="row"
        className={cn(STICKY, "bg-background px-5 py-3 font-normal group-hover:bg-subtle")}
      >
        <div className="flex flex-col gap-0.5">
          <div className="flex flex-wrap items-center gap-2">
            <Link
              to="/folders/$folderId"
              params={{ folderId: folder.id }}
              className="font-medium hover:underline"
            >
              {folder.label}
            </Link>
            <Badge tone={badge.tone}>{badge.text}</Badge>
          </div>
          <span className="text-xs text-muted-foreground">
            {folderSize(live, folder.id) ??
              byCount(holderCount, m.matrix_on_devices_one, () =>
                m.matrix_on_devices_other({ count: holderCount }),
              )}
          </span>
        </div>
      </th>
      <td className="border-l border-muted p-2">
        <div
          className="flex h-9 w-full items-center justify-center gap-1.5 rounded-md border border-border bg-muted text-[13px] font-medium"
          title={m.matrix_hub_cell_title({ folder: folder.label })}
        >
          <Database className="size-3.5" aria-hidden="true" />
          {m.matrix_hub_cell()}
        </div>
      </td>
      {devices.map((device) => (
        <MatrixCell
          key={device.id}
          overview={overview}
          live={live}
          folder={folder}
          device={device}
          draft={draft}
          onCycle={() => onCycle(folder.id, device.id)}
          onWhy={() => onWhy(folder.id, device.id)}
        />
      ))}
    </tr>
  );
}
