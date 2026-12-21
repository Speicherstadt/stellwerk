import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate } from "@tanstack/react-router";
import {
  FlaskConical,
  Folder,
  KeyRound,
  LayoutGrid,
  type LucideIcon,
  Monitor,
  TriangleAlert,
} from "lucide-react";
import type { ReactNode } from "react";
import { api } from "../backend";
import { type LinkState, useLiveUpdates } from "../backend/live";
import { overviewQuery, sessionQuery, statusQuery } from "../backend/queries";
import { cn } from "../lib/utils";
import { m } from "../paraglide/messages.js";
import { Switches } from "./app-switches";
import { Brand } from "./brand";

const INSTALLATION_URL = "https://speicherstadt.org/stellwerk/installation.html";
const RELEASES_URL = "https://github.com/Speicherstadt/stellwerk/releases";
const IS_DEMO_SITE = import.meta.env.VITE_DEMO_SITE === "1";

function hostOf(address: string): string {
  return address.replace(/^\w+:\/\//, "").replace(/:\d+$/, "");
}

type NavItem = {
  to: "/" | "/folders" | "/devices" | "/conflicts" | "/tokens";
  label: () => string;
  Icon: LucideIcon;
  exact?: boolean;
  count?: number;
  /** A count that asks for attention (open conflicts) instead of one that only informs */
  alert?: boolean;
};

// From lg on a column at the left; below it the same entries in rows under the bar, on a phone a
// grid of icons with their names under them (as in Spielstand, Haul and Namarr).
const navLink =
  "relative flex min-h-[52px] flex-col items-center justify-center gap-[3px] rounded-lg px-0.5 py-1.5 text-center text-[11px] leading-tight font-medium text-muted-foreground hover:bg-hover hover:text-strong sm:h-10 sm:min-h-0 sm:flex-row sm:gap-3 sm:px-3 sm:py-0 sm:text-left sm:text-sm [&.active]:bg-active [&.active]:text-strong";
const countPosition = "absolute top-1 right-[calc(50%-26px)] sm:static";

function NavCount({ count, alert }: { count: number; alert?: boolean }) {
  return alert ? (
    <span
      className={cn(
        countPosition,
        "rounded-full border border-warn-border bg-warn px-1.5 text-[11px] leading-4 font-semibold text-warn-foreground sm:text-xs sm:leading-[18px]",
      )}
    >
      {count}
    </span>
  ) : (
    <span className={cn(countPosition, "font-mono text-[11px] text-dim sm:text-xs")}>{count}</span>
  );
}

function NavLinks({ items }: { items: NavItem[] }) {
  return (
    <nav
      aria-label={m.nav_label()}
      className="grid basis-full grid-cols-5 gap-1 sm:flex sm:flex-wrap sm:gap-0.5 lg:basis-auto lg:flex-col lg:flex-nowrap"
    >
      {items.map(({ to, label, Icon, exact, count, alert }) => (
        <Link key={to} to={to} className={navLink} activeOptions={{ exact }}>
          <Icon className="size-4 shrink-0" aria-hidden="true" />
          <span className="max-w-full hyphens-auto sm:flex-grow">{label()}</span>
          {count !== undefined && <NavCount count={count} alert={alert} />}
        </Link>
      ))}
    </nav>
  );
}

function DemoNotice() {
  return (
    <section
      aria-label={m.demo_notice_title()}
      className="flex flex-col gap-1 rounded-[10px] border border-line-2 bg-card p-3 text-xs text-muted-foreground"
    >
      <span className="flex items-center gap-1.5 font-medium text-foreground">
        <FlaskConical className="size-3.5" aria-hidden="true" />
        {m.demo_notice_title()}
      </span>
      <span>{m.demo_notice_text()}</span>
      <a
        href={INSTALLATION_URL}
        target="_blank"
        rel="noreferrer"
        className="text-link underline hover:text-link-hover"
      >
        {m.demo_notice_install()}
      </a>
    </section>
  );
}

const LINK_DOT: Record<LinkState, string> = {
  open: "bg-ok",
  closed: "bg-danger",
  connecting: "bg-offline",
};

const LINK_TEXT: Record<LinkState, () => string> = {
  open: m.server_online,
  closed: m.server_offline,
  connecting: m.server_connecting,
};

/** The box in the sidebar's foot: whether the server is reachable, where it is, which revision
    and version, and logging out. */
function StatusBox({ link }: { link: LinkState }) {
  const { data: overview } = useQuery(overviewQuery);
  const queryClient = useQueryClient();
  const navigate = useNavigate();

  // Out in any case: a failed logout (session already gone, server down) must not keep the
  // admin on a page that no longer works.
  const logout = async () => {
    try {
      await api.logout();
    } finally {
      queryClient.removeQueries({ queryKey: sessionQuery.queryKey });
      await navigate({ to: "/login" });
    }
  };

  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 lg:flex-col lg:items-stretch lg:gap-1.5 lg:rounded-[10px] lg:border lg:border-line-2 lg:bg-card lg:p-4">
      <span className="flex items-center gap-2 text-[13px] font-medium text-strong" role="status">
        <span className={cn("size-2 shrink-0 rounded-full", LINK_DOT[link])} />
        {LINK_TEXT[link]()}
      </span>
      <span className="text-xs text-muted-foreground">
        {m.server_revision({ revision: overview?.revision ?? "…" })}
      </span>
      {overview && (
        <span className="hidden font-mono text-xs text-dim lg:block">
          {hostOf(overview.hub.address)}
        </span>
      )}
      {overview && (
        <a
          href={`${RELEASES_URL}/tag/v${overview.version}`}
          target="_blank"
          rel="noreferrer"
          title={m.nav_release_notes()}
          className="inline-flex min-h-6 items-center self-start font-mono text-xs text-dim hover:text-strong"
        >
          {m.app_version({ version: overview.version })}
        </a>
      )}
      {!IS_DEMO_SITE && (
        <button
          type="button"
          onClick={logout}
          className="inline-flex min-h-6 cursor-pointer items-center self-start text-xs text-link hover:text-link-hover"
        >
          {m.logout()}
        </button>
      )}
    </div>
  );
}

/** The page around every view but the login: the sidebar (a bar on small screens) and the content. */
export function Layout({ children }: { children: ReactNode }) {
  const { data: overview } = useQuery(overviewQuery);
  const { data: live } = useQuery(statusQuery);
  const link = useLiveUpdates();
  const conflicts = Object.values(live?.conflicts ?? {}).reduce(
    (sum, list) => sum + list.length,
    0,
  );
  const items: NavItem[] = [
    { to: "/", label: m.nav_overview, Icon: LayoutGrid, exact: true },
    { to: "/folders", label: m.nav_folders, Icon: Folder, count: overview?.folders.length },
    { to: "/devices", label: m.nav_devices, Icon: Monitor, count: overview?.devices.length },
    {
      to: "/conflicts",
      label: m.nav_conflicts,
      Icon: TriangleAlert,
      count: conflicts > 0 ? conflicts : undefined,
      alert: true,
    },
    { to: "/tokens", label: m.nav_tokens, Icon: KeyRound },
  ];

  return (
    <div className="flex min-h-dvh flex-col lg:flex-row">
      <a
        href="#main"
        className="sr-only z-50 rounded-lg bg-primary px-4 py-2 font-semibold text-primary-foreground focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
      >
        {m.nav_skip()}
      </a>
      {/* From lg the sidebar stays put at screen height, so it does not jump with the page
          length when switching pages. */}
      {/* The column keeps the sidebar's colour down the whole page; its content stays in view */}
      <aside className="border-b border-line-2 bg-sidebar lg:w-[232px] lg:shrink-0 lg:border-r lg:border-b-0">
        <div className="flex flex-wrap items-center gap-3 px-4 py-3 lg:sticky lg:top-0 lg:h-dvh lg:flex-col lg:flex-nowrap lg:items-stretch lg:gap-7 lg:overflow-y-auto lg:px-4 lg:py-6">
          <Link to="/" className="rounded-lg px-2">
            <Brand />
          </Link>
          <Switches className="ml-auto lg:hidden" />
          <NavLinks items={items} />
          <div className="flex basis-full flex-col gap-3 lg:mt-auto lg:basis-auto">
            {IS_DEMO_SITE && <DemoNotice />}
            <Switches className="hidden lg:flex" />
            <StatusBox link={link} />
          </div>
        </div>
      </aside>
      <main
        id="main"
        tabIndex={-1}
        className="min-w-0 flex-1 px-4 pt-7 pb-12 outline-none sm:px-10"
      >
        <div className="mx-auto flex max-w-[1160px] flex-col gap-6">{children}</div>
      </main>
    </div>
  );
}

export function PageHeader({
  title,
  description,
  actions,
}: {
  title: ReactNode;
  description?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-4">
      <div className="flex flex-col gap-1">
        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
        {description && <p className="text-muted-foreground">{description}</p>}
      </div>
      {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
    </div>
  );
}
