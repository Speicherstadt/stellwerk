import { expect, test } from "@playwright/test";

// Android-Handys ohne Agent (Syncthing-Fork): koppeln über den QR-Code des Servers, Einladungen
// und Status aus Sicht des Hubs. Die Demo hat pixel-9 und ein klopfendes Galaxy S25.

test("a phone scans the server's ID, is accepted and backs up its camera", async ({ page }) => {
  await page.goto("/devices");
  await page.getByRole("button", { name: "Gerät koppeln" }).click();
  const dialog = page.getByRole("dialog", { name: "Gerät koppeln" });
  await dialog.getByRole("tab", { name: "Android-Handy" }).click();
  await expect(
    dialog.getByRole("img", { name: "QR-Code mit der Geräte-ID des Servers" }),
  ).toBeVisible();
  await expect(dialog.getByText("7NWEN3C-CKTJNSA-XB6VQ3A", { exact: false })).toBeVisible();
  await expect(dialog.getByText("tcp://nas.local:22001")).toBeVisible();

  const knocked = dialog.getByRole("list", { name: "Handys, die sich gemeldet haben" });
  await expect(knocked.getByText("MFZWI3D-BONSGYC", { exact: true })).toBeVisible();
  await knocked.getByRole("button", { name: "Galaxy S25 annehmen" }).click();

  await expect(dialog.getByText("Handy angenommen")).toBeVisible();
  await expect(dialog.getByRole("checkbox", { name: /Kamera sichern/ })).toBeChecked();
  await dialog.getByRole("button", { name: "Handy mit 1 Ordner einrichten" }).click();
  await expect(dialog.getByText("Jetzt auf dem Handy")).toBeVisible();
  await expect(dialog.getByText("In der App: Ordnertyp „Nur senden“")).toBeVisible();
  await dialog.getByRole("button", { name: "Fertig" }).click();
  await expect(dialog).toBeHidden();

  const row = page.getByRole("row", { name: /Galaxy S25/ });
  await expect(row.getByText("Android · Syncthing-Fork · ohne Agent")).toBeVisible();
  await page.getByRole("link", { name: "Übersicht" }).click();
  await expect(
    page.getByRole("button", { name: /^Kamera Galaxy S25 auf Galaxy S25: Senden/ }),
  ).toBeVisible();
});

test("a typed device ID is checked before the phone is added", async ({ page }) => {
  await page.goto("/devices");
  await page.getByRole("button", { name: "Gerät koppeln" }).click();
  const dialog = page.getByRole("dialog", { name: "Gerät koppeln" });
  await dialog.getByRole("tab", { name: "Android-Handy" }).click();
  const field = dialog.getByLabel("Oder die Geräte-ID des Handys einfügen");
  await field.fill("not an id");
  await dialog.getByRole("button", { name: "Hinzufügen" }).click();
  await expect(dialog.getByText("not a Syncthing device ID")).toBeVisible();
  await field.fill("ylxzoxf rbg5xmr jvyr3ru mn3nypj 3zylv2v xhowrsg 6jbsfwv cy3tvaq");
  await dialog.getByRole("button", { name: "Hinzufügen" }).click();
  await expect(dialog.getByText("Handy angenommen")).toBeVisible();
  await expect(dialog.getByText("YLXZOXF-RBG5XMR")).toBeVisible();
});

test("an open invitation shows on the folder and needs someone", async ({ page }) => {
  await page.goto("/");
  const attention = page.getByRole("region", { name: "Braucht dich" });
  await expect(
    attention.getByText("Galaxy S25 wartet auf Freigabe", { exact: false }),
  ).toBeVisible();
  await expect(
    attention.getByText("pixel-9 hat die Einladung zu Documents noch nicht angenommen", {
      exact: false,
    }),
  ).toBeVisible();

  // In der Matrix: Einladung offen, und der Titel sagt, was in der App einzustellen ist.
  const cell = page.getByRole("button", { name: /^Documents auf pixel-9: Empfangen Einladung/ });
  await expect(cell).toHaveAttribute("title", /In der App: Ordnertyp „Nur empfangen“$/);

  await page.getByRole("link", { name: "Documents" }).first().click();
  const path = page.getByLabel("Pfad auf pixel-9");
  await expect(path).toBeDisabled();
  await expect(path).toHaveAttribute("placeholder", "Pfad wählst du in der App");
  await expect(page.getByText("Einladung offen – in der App annehmen")).toBeVisible();
  await expect(page.getByText("In der App: Ordnertyp „Nur empfangen“")).toBeVisible();

  await page.goto("/folders/photos");
  await expect(page.getByText("In der App: Ordnertyp „Nur senden“")).toBeVisible();
  await expect(page.getByRole("button", { name: "Ordner auf pixel-9 auswählen" })).toHaveCount(0);
});

test("a phone gets a folder in the matrix without being asked for a path", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: /^Music auf pixel-9: Aus/ }).click();
  await expect(page.getByText("Wo soll es auf dem Gerät liegen?")).toBeHidden();
  await page.getByRole("button", { name: "Anwenden" }).click();
  await expect(
    page.getByText("Angewendet. Alle Geräte haben die neue Konfiguration."),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: /^Music auf pixel-9: Beides/ })).toBeVisible();
});

test("a phone that knocked can be turned away", async ({ page }) => {
  await page.goto("/devices");
  const waiting = page.getByRole("region", { name: "Wartende Geräte" });
  await expect(waiting.getByText("von 192.168.1.42:51820", { exact: false })).toBeVisible();
  await waiting.getByRole("button", { name: "Galaxy S25 ablehnen" }).click();
  await expect(waiting.getByText("Galaxy S25")).toHaveCount(0);
  await expect(page.getByRole("row", { name: /Galaxy S25/ })).toHaveCount(0);
});
