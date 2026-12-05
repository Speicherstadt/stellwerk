import { expect, test } from "@playwright/test";

test("an unknown address says so and leads back", async ({ page }) => {
  await page.goto("/nirgendwo");
  await expect(page.getByRole("heading", { name: "Seite nicht gefunden" })).toBeVisible();
  await page.getByRole("link", { name: "Zur Übersicht" }).click();
  await expect(page.getByRole("heading", { name: "Übersicht" })).toBeVisible();
});

test("the sidebar stays put when switching between a long and a short page", async ({ page }) => {
  await page.goto("/");
  const language = page.getByLabel("Sprache");
  const before = await language.boundingBox();
  await page.getByRole("navigation").getByRole("link", { name: "Ordner" }).click();
  await expect(page.getByRole("heading", { name: "Ordner", level: 1 })).toBeVisible();
  expect(await language.boundingBox()).toEqual(before);
});
