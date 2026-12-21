import { Smartphone } from "lucide-react";
import { m } from "../paraglide/messages.js";

/** Marks a phone with Syncthing-Fork and no Stellwerk agent; the hint says what that means. */
export function NoAgentBadge() {
  return (
    <span
      className="inline-flex items-center gap-1 rounded bg-muted px-1.5 py-0.5 text-xs whitespace-nowrap"
      title={m.phone_badge_hint()}
    >
      <Smartphone className="size-3" aria-hidden="true" />
      {m.phone_badge()}
    </span>
  );
}
