import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import type { Folder, ShareChange } from "../api/types";
import { overviewQuery } from "../backend/queries";
import { demoApi } from "../demo/api";
import { DraftsProvider } from "./drafts";
import { FolderDevices } from "./folder-devices";
import { Matrix } from "./matrix";

const holder = vi.hoisted(() => ({ api: {} as Record<string, unknown> }));
vi.mock("../backend", () => ({ api: holder.api }));
vi.mock("@tanstack/react-router", async (load) => ({
  ...(await load<typeof import("@tanstack/react-router")>()),
  Link: ({ children }: { children: React.ReactNode }) => <span>{children}</span>,
}));

/** Saving waits until `answer` is called, so the test can edit meanwhile. */
function slowApi() {
  const demo = demoApi();
  const waiting: (() => void)[] = [];
  const applyShares = vi.fn(async (changes: ShareChange[]) => {
    await new Promise<void>((done) => waiting.push(done));
    return demo.applyShares(changes);
  });
  Object.assign(holder.api, demo, { applyShares });
  return { demo, applyShares, answer: () => act(async () => waiting.shift()?.()) };
}

function Page({ folder }: { folder?: string }) {
  const { data: overview } = useQuery(overviewQuery);
  if (!overview) return null;
  const shown = overview.folders.find((f: Folder) => f.id === folder);
  return shown ? (
    <FolderDevices overview={overview} live={undefined} folder={shown} />
  ) : (
    <Matrix overview={overview} live={undefined} />
  );
}

const show = (folder?: string) =>
  render(
    <QueryClientProvider client={new QueryClient()}>
      <DraftsProvider>
        <Page folder={folder} />
      </DraftsProvider>
    </QueryClientProvider>,
  );

const cell = (name: RegExp) => screen.findByRole("button", { name });

beforeEach(() => {
  for (const key of Object.keys(holder.api)) delete holder.api[key];
});

it("keeps what was changed in the matrix while the draft was being applied", async () => {
  const { demo, applyShares, answer } = slowApi();
  show();
  await userEvent.click(await cell(/^Photos auf laptop: Aus/));
  await userEvent.click(screen.getByRole("button", { name: "Anwenden" }));
  await userEvent.click(await cell(/^Music auf office-pc: Aus/));
  await answer();

  await screen.findByText("1 ungespeicherte Änderung.");
  await cell(/^Music auf office-pc: Beides/);
  await cell(/^Photos auf laptop: Beides/);
  expect(applyShares).toHaveBeenCalledTimes(1);
  expect(
    (await demo.overview()).shares.some((s) => s.folderId === "music" && s.deviceId === "office"),
  ).toBe(false);
});

it("keeps a cell set back while its change was being applied", async () => {
  const { answer } = slowApi();
  show();
  await userEvent.click(await cell(/^Photos auf laptop: Aus/));
  await userEvent.click(screen.getByRole("button", { name: "Anwenden" }));
  for (const mode of ["Beides", "Sende", "Empf"]) {
    await userEvent.click(await cell(new RegExp(`^Photos auf laptop: ${mode}`)));
  }
  await answer();
  await screen.findByText("1 ungespeicherte Änderung.");
  await cell(/^Photos auf laptop: Aus/);
});

it("keeps what was changed on the folder page while it was being saved", async () => {
  const { answer } = slowApi();
  show("projects");
  const path = await screen.findByLabelText("Pfad auf laptop");
  await userEvent.type(path, "-a");
  await userEvent.click(screen.getByRole("button", { name: "Speichern" }));
  await userEvent.type(path, "b");
  await answer();
  await waitFor(() =>
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "Speichern" }).disabled).toBe(
      false,
    ),
  );
  expect((path as HTMLInputElement).value).toMatch(/-ab$/);
});
