import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Folder } from "../api/types";
import { FolderRemove } from "./folder-remove";
import { NoticeProvider } from "./notice";

const api = vi.hoisted(() => ({ deleteFolder: vi.fn() }));
vi.mock("../backend", () => ({ api }));
const navigate = vi.hoisted(() => vi.fn());
const location = vi.hoisted(() => ({ pathname: "" }));
vi.mock("@tanstack/react-router", () => ({
  useNavigate: () => navigate,
  useRouter: () => ({ state: { location } }),
}));

const folder: Folder = {
  id: "fotos",
  label: "Fotos",
  syncthingFolderId: "st-fotos",
  versioning: { type: "staggered", max_age_days: 365 },
  ignorePatterns: [],
  createdAt: 0,
};

const show = () =>
  render(
    <QueryClientProvider client={new QueryClient()}>
      <NoticeProvider>
        <FolderRemove folder={folder} />
      </NoticeProvider>
    </QueryClientProvider>,
  );

describe("FolderRemove", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    location.pathname = "/folders/fotos";
    api.deleteFolder.mockResolvedValue({ hubCopyDeleted: false });
  });

  it("keeps the copy on the server unless asked", async () => {
    show();
    await userEvent.click(screen.getByRole("button", { name: "Entfernen …" }));
    expect(screen.getByRole("dialog", { name: "„Fotos“ entfernen?" })).toBeTruthy();
    expect(screen.getByRole("checkbox")).toHaveProperty("checked", false);
    await userEvent.click(screen.getByRole("button", { name: "Ordner entfernen" }));
    expect(api.deleteFolder).toHaveBeenCalledWith("fotos", false);
    await vi.waitFor(() => expect(navigate).toHaveBeenCalledWith({ to: "/folders" }));
  });

  it("deletes the copy with its versions when ticked", async () => {
    show();
    await userEvent.click(screen.getByRole("button", { name: "Entfernen …" }));
    await userEvent.click(screen.getByRole("checkbox", { name: /Kopie auf dem Server/ }));
    await userEvent.click(screen.getByRole("button", { name: "Ordner entfernen" }));
    expect(api.deleteFolder).toHaveBeenCalledWith("fotos", true);
  });

  const removeWithCopy = async () => {
    await userEvent.click(screen.getByRole("button", { name: "Entfernen …" }));
    await userEvent.click(screen.getByRole("checkbox"));
    await userEvent.click(screen.getByRole("button", { name: "Ordner entfernen" }));
  };

  it("says when the copy could not be deleted, until that is closed", async () => {
    show();
    await removeWithCopy();
    // The open dialog hides the page behind it from screen readers; in the app it goes with the page.
    const notice = await screen.findByRole("alert", { hidden: true });
    expect(notice.textContent).toMatch(/„Fotos“ ist entfernt, aber seine Kopie .* „Reste/);
    await userEvent.keyboard("{Escape}");
    await userEvent.click(screen.getByRole("button", { name: "Meldung schließen" }));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("says nothing about a copy that is deleted or meant to stay", async () => {
    api.deleteFolder.mockResolvedValue({ hubCopyDeleted: true });
    show();
    await removeWithCopy();
    await vi.waitFor(() => expect(navigate).toHaveBeenCalled());
    expect(screen.queryByRole("alert", { hidden: true })).toBeNull();
  });

  it("leaves whoever has gone to another page meanwhile where they are", async () => {
    const waiting: (() => void)[] = [];
    api.deleteFolder.mockImplementation(async () => {
      await new Promise<void>((done) => waiting.push(done));
      return { hubCopyDeleted: false };
    });
    show();
    await removeWithCopy();
    location.pathname = "/devices";
    waiting.shift()?.();
    // The message comes with them.
    await screen.findByRole("alert", { hidden: true });
    await new Promise((done) => setTimeout(done, 50));
    expect(navigate).not.toHaveBeenCalled();
  });

  it("removes nothing when cancelled, and forgets the tick", async () => {
    show();
    await userEvent.click(screen.getByRole("button", { name: "Entfernen …" }));
    await userEvent.click(screen.getByRole("checkbox"));
    await userEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    expect(api.deleteFolder).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: "Entfernen …" }));
    expect(screen.getByRole("checkbox")).toHaveProperty("checked", false);
  });
});
