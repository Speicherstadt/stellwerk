import { useQuery } from "@tanstack/react-query";
import { ArrowUp, Folder, FolderOpen, House } from "lucide-react";
import { type FormEvent, useState } from "react";
import type { Device, Directory } from "../api/types";
import { api } from "../backend";
import { directoryName, isAt, placeOf, subfolder } from "../lib/paths";
import { m } from "../paraglide/messages.js";
import { Button } from "./ui/button";
import { Dialog, DialogContent, DialogTrigger } from "./ui/dialog";
import { ErrorNote } from "./ui/feedback";
import { Input } from "./ui/input";

/**
 * A button that opens the device's folders, listed by its agent, and hands back the one picked.
 * Starts at `value` when set, else in the home directory; where `value` is the folder's own
 * directory, one level above, so that another pick moves it.
 */
export function FolderPicker({
  device,
  value,
  folder,
  onPick,
  disabled,
}: {
  device: Device;
  value: string;
  /** Name of the synced folder, to offer a directory of that name in the one picked. */
  folder?: string;
  onPick: (path: string) => void;
  disabled?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const name = folder === undefined ? undefined : directoryName(folder);
  const stored = value.trim();
  const start = name ? placeOf(stored, name) : stored;
  const label = device.online
    ? m.picker_open({ device: device.name })
    : m.picker_offline({ device: device.name });
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button
          type="button"
          variant="outline"
          size="icon"
          aria-label={label}
          title={label}
          disabled={disabled || !device.online}
        >
          <FolderOpen aria-hidden="true" />
        </Button>
      </DialogTrigger>
      {open && (
        <Browser
          device={device}
          start={start}
          kept={stored && start === stored ? stored : undefined}
          name={name}
          onPick={(path) => {
            onPick(path);
            setOpen(false);
          }}
          onCancel={() => setOpen(false)}
        />
      )}
    </Dialog>
  );
}

function Browser({
  device,
  start,
  kept,
  name,
  onPick,
  onCancel,
}: {
  device: Device;
  start: string;
  /** The folder's directory with a name of its own: taken as it is unless a subfolder is wanted. */
  kept: string | undefined;
  name: string | undefined;
  onPick: (path: string) => void;
  onCancel: () => void;
}) {
  const [path, setPath] = useState(start);
  const [typed, setTyped] = useState<string>();
  const [chosen, setChosen] = useState<boolean>();
  const listing = useQuery({
    queryKey: ["browse", device.id, path],
    queryFn: () => api.browse(device.id, path),
    retry: false,
    staleTime: 10_000,
  });
  const directory = listing.data;
  const go = (next: string) => {
    setTyped(undefined);
    setPath(next);
  };
  const below = directory && name ? subfolder(directory.path, name, device.os) : undefined;
  const inSubfolder = chosen ?? !(kept && directory && isAt(kept, directory, device.os));
  const picked = inSubfolder && below ? below : directory?.path;

  return (
    <DialogContent
      title={m.picker_title({ device: device.name })}
      description={m.picker_description()}
    >
      <PathBar
        directory={directory}
        text={typed ?? directory?.path ?? path}
        onType={setTyped}
        go={go}
      />
      <div className="h-72 min-h-32 overflow-y-auto rounded-md border border-border p-1">
        {listing.isPending && (
          <p className="p-3 text-sm text-muted-foreground">{m.picker_loading()}</p>
        )}
        <ErrorNote error={listing.error} className="p-3" />
        {directory?.dirs.length === 0 && (
          <p className="p-3 text-sm text-muted-foreground">{m.picker_empty()}</p>
        )}
        {directory && directory.dirs.length > 0 && (
          <ul aria-label={m.picker_list()}>
            {directory.dirs.map((entry) => (
              <li key={entry.path}>
                <button
                  type="button"
                  className="flex w-full cursor-pointer items-center gap-2 rounded px-2.5 py-2 text-left text-sm hover:bg-muted"
                  onClick={() => go(entry.path)}
                >
                  <Folder className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
                  <span className="truncate">{entry.name}</span>
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      {below && (
        <label className="flex cursor-pointer items-start gap-3 pointer-coarse:min-h-11">
          <input
            type="checkbox"
            className="mt-0.5 size-4 accent-primary"
            checked={inSubfolder}
            onChange={(e) => setChosen(e.target.checked)}
          />
          <span className="flex min-w-0 flex-col gap-0.5">
            <span className="text-sm font-medium wrap-anywhere">
              {m.picker_subfolder({ folder: name ?? "" })}
            </span>
            <span className="font-mono text-[13px] break-all text-muted-foreground">{picked}</span>
          </span>
        </label>
      )}
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" onClick={onCancel}>
          {m.cancel()}
        </Button>
        <Button type="button" disabled={!picked} onClick={() => picked && onPick(picked)}>
          {m.picker_choose()}
        </Button>
      </div>
    </DialogContent>
  );
}

/** Up, home, the drives, and the path to type. */
function PathBar({
  directory,
  text,
  onType,
  go,
}: {
  directory: Directory | undefined;
  /** The path as typed so far, or the one shown. */
  text: string;
  onType: (path: string) => void;
  go: (path: string) => void;
}) {
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (text !== directory?.path) go(text);
  };
  return (
    <>
      <form onSubmit={submit} className="flex gap-2">
        <Button
          type="button"
          variant="outline"
          size="icon"
          aria-label={m.picker_up()}
          title={m.picker_up()}
          disabled={!directory?.parent}
          onClick={() => directory?.parent && go(directory.parent)}
        >
          <ArrowUp aria-hidden="true" />
        </Button>
        <Button
          type="button"
          variant="outline"
          size="icon"
          aria-label={m.picker_home()}
          title={m.picker_home()}
          onClick={() => go("")}
        >
          <House aria-hidden="true" />
        </Button>
        <Input
          aria-label={m.picker_path()}
          className="font-mono"
          value={text}
          onChange={(e) => onType(e.target.value)}
        />
      </form>
      {directory && directory.roots.length > 1 && (
        <div className="flex flex-wrap gap-2">
          {directory.roots.map((root) => (
            <Button key={root} type="button" variant="ghost" size="sm" onClick={() => go(root)}>
              {root}
            </Button>
          ))}
        </div>
      )}
    </>
  );
}
