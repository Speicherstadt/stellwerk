import { type QueryClient, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { type Overview, type UiMessage, uiMessageSchema } from "../api/types";
import { eventsQuery, leftoversQuery, overviewQuery, statusQuery } from "./queries";

const MIN_RETRY_MS = 1_000;
const MAX_RETRY_MS = 30_000;
/** The Zentrale says something at least every 20 s (`api/live.rs`); after this the link is dead. */
const SILENCE_MS = 50_000;
/** The activity is a request of its own, so a running sync does not repeat it with every update. */
const EVENTS_EVERY_MS = 5_000;

const onlineKey = (ids: readonly string[]) => [...ids].sort().join(",");

/** Whether the live link to the Zentrale is up; the demo has no server and is always "open". */
export type LinkState = "connecting" | "open" | "closed";

/** Whether the overview does not show the revision or who is online as the update says. */
function outdated(overview: Overview | undefined, update: UiMessage): boolean {
  const online = overview?.devices.filter((d) => d.online).map((d) => d.id) ?? [];
  return overview?.revision !== update.revision || onlineKey(online) !== onlineKey(update.online);
}

/**
 * Loads the overview for an update. A request already under way is waited for, not restarted:
 * with updates coming faster than it answers it would never finish. Its answer may be older than
 * the update, then it is asked once more.
 */
async function loadOverview(queryClient: QueryClient, update: UiMessage): Promise<void> {
  const load = () => queryClient.fetchQuery({ ...overviewQuery, staleTime: 0 });
  if (outdated(await load(), update)) await load();
  await queryClient.invalidateQueries({ queryKey: leftoversQuery.queryKey });
}

/** Named timers; setting one again replaces it. */
function createTimers<Name extends string>() {
  const running = new Map<Name, ReturnType<typeof setTimeout>>();
  const clear = (name: Name) => {
    clearTimeout(running.get(name));
    running.delete(name);
  };
  return {
    clear,
    has: (name: Name) => running.has(name),
    set: (name: Name, run: () => void, ms: number) => {
      clear(name);
      const timer = setTimeout(() => {
        running.delete(name);
        run();
      }, ms);
      running.set(name, timer);
    },
    clearAll: () => {
      for (const name of [...running.keys()]) clear(name);
    },
  };
}

/**
 * Keeps `/api/ws` connected and the query cache up to date with it, until the returned function
 * is called. Reconnects with a growing pause, at once when the browser is online or shown again.
 */
function connectLive(queryClient: QueryClient, onLink: (link: LinkState) => void): () => void {
  const timers = createTimers<"retry" | "silence" | "events">();
  let socket: WebSocket | undefined;
  let delay = MIN_RETRY_MS;

  /** Forgets a connection; a dead one would report its end only much later. */
  const drop = () => {
    timers.clear("silence");
    if (!socket) return;
    socket.onopen = null;
    socket.onmessage = null;
    socket.onclose = null;
    socket.close();
    socket = undefined;
  };
  const lose = () => {
    drop();
    onLink("closed");
    timers.set("retry", connect, delay);
    delay = Math.min(delay * 2, MAX_RETRY_MS);
  };
  const heard = () => timers.set("silence", lose, SILENCE_MS);

  const loadEvents = () => {
    if (timers.has("events")) return;
    const loaded = queryClient.getQueryState(eventsQuery.queryKey)?.dataUpdatedAt ?? 0;
    timers.set(
      "events",
      () => void queryClient.invalidateQueries({ queryKey: eventsQuery.queryKey }),
      Math.max(0, loaded + EVENTS_EVERY_MS - Date.now()),
    );
  };
  const receive = (text: string) => {
    const parsed = uiMessageSchema.safeParse(JSON.parse(text));
    // Anything else, such as "alive", only shows that the connection works.
    if (!parsed.success) return;
    const update = parsed.data;
    // A poll still in flight would overwrite this newer state with its older answer: cancel
    // it, and set the state once the cancelled fetch has settled (it reverts on cancel).
    void queryClient
      .cancelQueries({ queryKey: statusQuery.queryKey })
      .then(() => queryClient.setQueryData(statusQuery.queryKey, update.status));
    if (outdated(queryClient.getQueryData(overviewQuery.queryKey), update)) {
      // A failure shows where the overview is used; the next update tries again.
      loadOverview(queryClient, update).catch(() => undefined);
    }
    loadEvents();
  };

  function connect() {
    const scheme = window.location.protocol === "https:" ? "wss" : "ws";
    socket = new WebSocket(`${scheme}://${window.location.host}/api/ws`);
    heard();
    socket.onopen = () => {
      delay = MIN_RETRY_MS;
      heard();
      onLink("open");
    };
    socket.onmessage = (event) => {
      heard();
      receive(String(event.data));
    };
    socket.onclose = lose;
  }

  const wake = () => {
    if (document.visibilityState === "hidden" || !timers.has("retry")) return;
    timers.clear("retry");
    delay = MIN_RETRY_MS;
    connect();
  };
  window.addEventListener("online", wake);
  document.addEventListener("visibilitychange", wake);
  connect();
  return () => {
    window.removeEventListener("online", wake);
    document.removeEventListener("visibilitychange", wake);
    timers.clearAll();
    drop();
  };
}

/** [`connectLive`] while the page is shown. Not in demo mode, which has no server. */
export function useLiveUpdates(): LinkState {
  const queryClient = useQueryClient();
  const [link, setLink] = useState<LinkState>(import.meta.env.VITE_DEMO ? "open" : "connecting");
  useEffect(
    () => (import.meta.env.VITE_DEMO ? undefined : connectLive(queryClient, setLink)),
    [queryClient],
  );
  return link;
}
