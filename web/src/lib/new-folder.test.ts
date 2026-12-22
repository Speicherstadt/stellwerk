import { describe, expect, it, vi } from "vitest";
import { ApiError, type Folder } from "../api/types";
import { demoApi } from "../demo/api";
import { saveNewFolder } from "./new-folder";

describe("saveNewFolder", () => {
  it("goes on with the folder already created when the server refused the path", async () => {
    const api = demoApi();
    const { devices, folders: before } = await api.overview();
    const device = devices[0];
    const applyShares = vi
      .fn(api.applyShares)
      .mockRejectedValueOnce(new ApiError(400, "would share a directory"));
    const refusing = { ...api, applyShares };
    const onCreated = vi.fn<(folder: Folder) => void>();

    await expect(
      saveNewFolder(refusing, { label: "Fotos", device, path: "" }, undefined, onCreated),
    ).rejects.toThrow("share a directory");
    const created = onCreated.mock.calls[0]?.[0];
    await saveNewFolder(
      refusing,
      { label: "Bilder", device, path: "~/Bilder" },
      created,
      onCreated,
    );

    const { folders, shares } = await api.overview();
    expect(folders).toHaveLength(before.length + 1);
    expect(folders.find((f) => f.id === created?.id)?.label).toBe("Bilder");
    expect(shares.find((s) => s.folderId === created?.id)?.path).toBe("~/Bilder");
    expect(onCreated).toHaveBeenCalledTimes(1);
  });
});
