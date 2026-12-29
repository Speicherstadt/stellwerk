import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Api, Device } from "../api/types";
import { demoApi } from "../demo/api";
import { PathField } from "./path-field";

const holder = vi.hoisted(() => ({ api: {} as Record<string, unknown> }));
vi.mock("../backend", () => ({ api: holder.api }));

/** Das Feld für einen Ordner auf einem Gerät der Demo, Auswahl offen; `patch` ersetzt Aufrufe. */
const openPicker = async (
  value: string,
  folder = "Disney Dreamlight Valley",
  name = "workbench",
  patch: Partial<Api> = {},
) => {
  const demo = demoApi();
  Object.assign(holder.api, demo, patch);
  const { devices } = await demo.overview();
  const device = devices.find((d) => d.name === name) as Device;
  const onChange = vi.fn();
  render(
    <QueryClientProvider client={new QueryClient()}>
      <PathField device={device} value={value} onChange={onChange} folder={folder} placeholder="" />
    </QueryClientProvider>,
  );
  await userEvent.click(screen.getByRole("button", { name: `Ordner auf ${name} auswählen` }));
  return onChange;
};
const enter = async (name: string) => userEvent.click(await screen.findByRole("button", { name }));
const choose = () => enter("Diesen Ordner wählen");

it("keeps the synced folder's own directory when another place is picked", async () => {
  const onChange = await openPicker("/home/demo/Documents/Disney Dreamlight Valley");
  await enter("Eine Ebene höher");
  await enter("Downloads");
  await screen.findByText("/home/demo/Downloads/Disney Dreamlight Valley");
  await choose();
  expect(onChange).toHaveBeenCalledWith("/home/demo/Downloads/Disney Dreamlight Valley");
});

it("takes the directory itself once the subfolder is unchecked", async () => {
  const onChange = await openPicker("");
  await enter("Downloads");
  await userEvent.click(await screen.findByRole("checkbox", { name: /Disney Dreamlight Valley/ }));
  await choose();
  expect(onChange).toHaveBeenCalledWith("/home/demo/Downloads");
});

it("does not nest a directory that already has the folder's name", async () => {
  const onChange = await openPicker("", "pictures");
  await enter("Pictures");
  await vi.waitFor(() => expect(screen.queryByRole("checkbox")).toBeNull());
  await choose();
  expect(onChange).toHaveBeenCalledWith("/home/demo/Pictures");
});

it("leaves a stored path with another name as it is until another place is picked", async () => {
  const onChange = await openPicker("/home/demo/Pictures", "Photos");
  expect(await screen.findByRole("checkbox")).toHaveProperty("checked", false);
  await choose();
  expect(onChange).toHaveBeenLastCalledWith("/home/demo/Pictures");

  await userEvent.click(screen.getByRole("button", { name: "Ordner auf workbench auswählen" }));
  await enter("Eine Ebene höher");
  await enter("Downloads");
  await screen.findByText("/home/demo/Downloads/Photos");
  await choose();
  expect(onChange).toHaveBeenLastCalledWith("/home/demo/Downloads/Photos");
});

it("knows a stored path with ~ again after a detour", async () => {
  await openPicker("~/Pictures/", "Photos");
  await enter("Phone");
  expect(await screen.findByRole("checkbox")).toHaveProperty("checked", true);
  await enter("Eine Ebene höher");
  await screen.findByRole("button", { name: "Phone" });
  expect(screen.getByRole("checkbox")).toHaveProperty("checked", false);
});

it("offers the subfolder in the home directory while no path is set", async () => {
  const onChange = await openPicker("", "Photos");
  await screen.findByText("/home/demo/Photos");
  await choose();
  expect(onChange).toHaveBeenCalledWith("/home/demo/Photos");
});

it("leaves a stored ~ path with another name as it is on Windows", async () => {
  // Wie crates/agent/src/browse.rs unter Windows antwortet; die Demo ließe das `/` stehen.
  const onChange = await openPicker("~/Games", "Hades", "laptop", {
    browse: async () => ({
      path: "C:\\Users\\demo\\Games",
      parent: "C:\\Users\\demo",
      dirs: [],
      home: "C:\\Users\\demo",
      roots: ["C:\\"],
    }),
  });
  await screen.findByRole("checkbox");
  await choose();
  expect(onChange).toHaveBeenCalledWith("C:\\Users\\demo\\Games");
});
