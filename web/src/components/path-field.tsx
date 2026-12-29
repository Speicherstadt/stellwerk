import { useQuery } from "@tanstack/react-query";
import { useId } from "react";
import type { Device } from "../api/types";
import { api } from "../backend";
import { isInHome } from "../lib/paths";
import { m } from "../paraglide/messages.js";
import { FolderPicker } from "./folder-picker";
import { Input } from "./ui/input";

/**
 * Wo ein Ordner auf einem Gerät liegt: getippt oder in dessen Ordnerauswahl gewählt. Leer landet ein
 * neuer Ordner in `placeholder`; hat das Gerät dieses Verzeichnis schon, steht das darunter.
 */
export function PathField({
  device,
  value,
  onChange,
  onPick = onChange,
  folder,
  placeholder,
  label,
  id,
  disabled,
  shared = false,
}: {
  device: Device;
  value: string;
  onChange: (path: string) => void;
  /** What a pick from the picker does; typing the same by default. */
  onPick?: (path: string) => void;
  /** Name of the synced folder: a pick puts it into a directory of that name. */
  folder?: string;
  placeholder: string;
  label?: string;
  id?: string;
  disabled?: boolean;
  /** Das Gerät hat den Ordner schon: Leer bleibt er, wo er ist. */
  shared?: boolean;
}) {
  const noteId = useId();
  const byDefault = !shared && !value.trim();
  const home = useQuery({
    queryKey: ["browse", device.id, ""],
    queryFn: () => api.browse(device.id, ""),
    enabled: byDefault && device.online,
    retry: false,
    staleTime: 10_000,
  }).data;
  const exists = byDefault && home !== undefined && isInHome(placeholder, home, device.os);
  return (
    <div>
      <div className="flex gap-2">
        <Input
          id={id}
          aria-label={label}
          aria-describedby={exists ? noteId : undefined}
          className="font-mono"
          value={value}
          placeholder={placeholder}
          disabled={disabled}
          onChange={(e) => onChange(e.target.value)}
        />
        <FolderPicker
          device={device}
          value={value}
          folder={folder}
          disabled={disabled}
          onPick={onPick}
        />
      </div>
      {/* Immer da, sonst liest ein Screenreader den Hinweis nicht vor, der beim Tippen des Namens kommt. */}
      <div aria-live="polite">
        {exists && (
          <p id={noteId} className="mt-1.5 text-[13px] wrap-anywhere text-muted-foreground">
            {m.path_exists({ path: placeholder, device: device.name })}
          </p>
        )}
      </div>
    </div>
  );
}
