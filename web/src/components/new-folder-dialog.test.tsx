import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { type Api, ApiError } from "../api/types";
import { demoApi } from "../demo/api";
import { NewFolderDialog } from "./new-folder-dialog";

const holder = vi.hoisted(() => ({ api: {} as Record<string, unknown> }));
vi.mock("../backend", () => ({ api: holder.api }));

/** The dialog, open, on a demo whose calls `patch` can watch or refuse. */
const openDialog = async (patch: (demo: Api) => Partial<Api>) => {
  const demo = demoApi();
  Object.assign(holder.api, demo, patch(demo));
  const client = new QueryClient();
  client.setQueryData(["overview"], await demo.overview());
  render(
    <QueryClientProvider client={client}>
      <NewFolderDialog />
    </QueryClientProvider>,
  );
  await userEvent.click(screen.getByRole("button", { name: "Neuer Ordner" }));
};

it("keeps one folder when the path was refused", async () => {
  await openDialog((demo) => ({
    createFolder: vi.fn(demo.createFolder),
    applyShares: vi
      .fn(demo.applyShares)
      .mockRejectedValueOnce(new ApiError(400, "would share a directory")),
  }));
  await userEvent.type(screen.getByLabelText("Name"), "Neu");
  await userEvent.click(screen.getByRole("button", { name: "Anlegen" }));
  await screen.findByText(/would share a directory/);
  await userEvent.click(screen.getByRole("button", { name: "Anlegen" }));
  await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(holder.api.createFolder).toHaveBeenCalledTimes(1);
  expect(holder.api.applyShares).toHaveBeenCalledTimes(2);
});

it("ignores the Proton prefix before a device gets the folder", async () => {
  const calls: string[] = [];
  await openDialog((demo) => ({
    updateFolder: vi.fn(async (id, patch) => {
      calls.push(`ignore ${patch.ignorePatterns?.join(" ")}`);
      await demo.updateFolder(id, patch);
    }),
    applyShares: vi.fn(async (changes) => {
      calls.push("share");
      return demo.applyShares(changes);
    }),
  }));
  await userEvent.type(screen.getByLabelText("Name"), "Hades");
  await userEvent.click(screen.getByRole("checkbox", { name: /^Entwicklung/ }));
  await userEvent.click(screen.getByRole("checkbox", { name: /^Spiel \(Proton\)/ }));
  await userEvent.click(screen.getByRole("checkbox", { name: /^Entwicklung/ }));
  await userEvent.click(screen.getByRole("button", { name: "Anlegen" }));
  await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(calls).toEqual(["ignore prefix pfx", "share"]);
});

it("sets no patterns without a template", async () => {
  await openDialog((demo) => ({ updateFolder: vi.fn(demo.updateFolder) }));
  await userEvent.type(screen.getByLabelText("Name"), "Fotos");
  await userEvent.click(screen.getByRole("button", { name: "Anlegen" }));
  await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(holder.api.updateFolder).not.toHaveBeenCalled();
});

const pickDownloads = async () => {
  await userEvent.click(screen.getByRole("button", { name: "Ordner auf workbench auswählen" }));
  await userEvent.click(await screen.findByRole("button", { name: "Downloads" }));
  await vi.waitFor(() =>
    expect(screen.getByLabelText("Pfad")).toHaveProperty("value", "/home/demo/Downloads"),
  );
};
const choose = () => userEvent.click(screen.getByRole("button", { name: "Diesen Ordner wählen" }));
const path = () => screen.getByRole("textbox", { name: "Ordner auf workbench" });

it("puts a folder named by hand into a directory of that name", async () => {
  await openDialog(() => ({}));
  await userEvent.type(screen.getByLabelText("Name"), "Hades");
  await pickDownloads();
  await choose();
  expect(path()).toHaveProperty("value", "/home/demo/Downloads/Hades");
  // Der getippte Name bleibt auch bei der nächsten Auswahl, und nichts wird verschachtelt.
  await userEvent.click(screen.getByRole("button", { name: "Ordner auf workbench auswählen" }));
  await userEvent.click(await screen.findByRole("button", { name: "Eine Ebene höher" }));
  await userEvent.click(await screen.findByRole("button", { name: "Pictures" }));
  await screen.findByText("/home/demo/Pictures/Hades");
  await choose();
  expect(path()).toHaveProperty("value", "/home/demo/Pictures/Hades");
  expect(screen.getByLabelText("Name")).toHaveProperty("value", "Hades");
});

it("takes the directory as it is while the name follows it", async () => {
  await openDialog(() => ({}));
  const name = screen.getByLabelText("Name");
  // Ein wieder gelöschter Name ist keiner.
  await userEvent.type(name, "Hades");
  await userEvent.clear(name);
  await pickDownloads();
  expect(screen.queryByRole("checkbox", { name: /Unterordner/ })).toBeNull();
  await choose();
  expect(path()).toHaveProperty("value", "/home/demo/Downloads");
  expect(name).toHaveProperty("value", "Downloads");
});

it("keeps a name typed by hand that matches the end of the path", async () => {
  await openDialog(() => ({}));
  await userEvent.type(screen.getByLabelText("Name"), "Downloads");
  await pickDownloads();
  await choose();
  await userEvent.click(screen.getByRole("button", { name: "Ordner auf workbench auswählen" }));
  await userEvent.click(await screen.findByRole("button", { name: "Pictures" }));
  await screen.findByText("/home/demo/Pictures/Downloads");
  await userEvent.click(screen.getByRole("checkbox", { name: /Unterordner/ }));
  await choose();
  expect(path()).toHaveProperty("value", "/home/demo/Pictures");
  expect(screen.getByLabelText("Name")).toHaveProperty("value", "Downloads");
});

it("does not take spaces for a name typed by hand", async () => {
  await openDialog(() => ({}));
  await userEvent.type(screen.getByLabelText("Name"), "  ");
  await pickDownloads();
  await choose();
  expect(path()).toHaveProperty("value", "/home/demo/Downloads");
  expect(screen.getByLabelText("Name")).toHaveProperty("value", "Downloads");
});
