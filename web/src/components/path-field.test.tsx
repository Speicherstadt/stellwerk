import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import type { Device } from "../api/types";
import { demoApi } from "../demo/api";
import { defaultPath } from "../lib/paths";
import { PathField } from "./path-field";

const holder = vi.hoisted(() => ({ api: {} as Record<string, unknown> }));
vi.mock("../backend", () => ({ api: holder.api }));

/** Das Feld für den Ordner `folder` auf einem Gerät der Demo, bis dessen Antwort da ist. */
const show = async (
  folder: string,
  { online = true, ...props }: { value?: string; shared?: boolean; online?: boolean } = {},
) => {
  const demo = demoApi();
  const browse = vi.fn(demo.browse);
  Object.assign(holder.api, demo, { browse });
  const { devices } = await demo.overview();
  const device = { ...(devices.find((d) => d.name === "workbench") as Device), online };
  const client = new QueryClient();
  const placeholder = defaultPath(folder);
  render(
    <QueryClientProvider client={client}>
      <PathField device={device} value="" onChange={vi.fn()} placeholder={placeholder} {...props} />
    </QueryClientProvider>,
  );
  await vi.waitFor(() => expect(client.isFetching()).toBe(0));
  return browse;
};
const note = () => screen.queryByText(/gibt es auf workbench schon/);

it("says when the default path is a directory the device already has", async () => {
  await show("Documents");
  expect(await screen.findByText(/^~\/Documents gibt es auf workbench schon/)).toBeTruthy();
  expect(screen.getByRole("textbox").getAttribute("aria-describedby")).toBe(note()?.id);
  expect(note()?.closest('[aria-live="polite"]')).toBeTruthy();
});

it("says nothing about a directory that is new", async () => {
  const browse = await show("Hades");
  expect(browse).toHaveBeenCalled();
  expect(note()).toBeNull();
});

it.each([
  ["a path that was chosen", { value: "/home/demo/Documents" }],
  ["a folder that stays where it is", { shared: true }],
  ["a device that is offline", { online: false }],
])("asks nothing for %s", async (_case, props) => {
  const browse = await show("Documents", props);
  expect(browse).not.toHaveBeenCalled();
  expect(note()).toBeNull();
});
