import { expect, open, test } from "nsh/test";

const page = (colorScheme: "light" | "dark", storage: Record<string, string> = {}) =>
  open("..", {
    width: 880,
    height: 640,
    colorScheme,
    storage: { page: "data-table", bare: "1", ...storage },
  });

const openMenu = async (app: Awaited<ReturnType<typeof page>>, trigger: string, probe: string) => {
  for (let attempt = 0; attempt < 3; attempt++) {
    await app.press(trigger);
    try {
      await app.waitFor(probe, { timeout: 1500 });
      return;
    } catch {}
  }
  await app.waitFor(probe);
};

const emails = (texts: string[]) => texts.filter((t) => t.includes("@example.com"));

test("data-table: typing in the filter keeps the matching emails", async () => {
  const app = await page("light");
  expect(app.texts()).toContain("0 of 5 row(s) selected.");
  await app.type("Filter emails...", "mon");
  await app.waitFor("0 of 1 row(s) selected.");
  expect(emails(app.texts())).toEqual(["monserrat44@example.com"]);
  await app.type("id:filter", "zz");
  await app.waitFor("No results.");
  await app.clear("id:filter");
  await app.waitFor("0 of 5 row(s) selected.");
});

test("data-table: the Email header sorts ascending, then descending", async () => {
  const app = await page("light");
  await app.press("Email");
  await app.waitUntil(() => emails(app.texts())[0] === "abe45@example.com");
  expect(emails(app.texts())).toEqual([
    "abe45@example.com",
    "carmella@example.com",
    "ken99@example.com",
    "monserrat44@example.com",
    "silas22@example.com",
  ]);
  await app.press("Email");
  await app.waitUntil(() => emails(app.texts())[0] === "silas22@example.com");
});

test("data-table: rows selected one by one and all at once are counted", async () => {
  const app = await page("light");
  await app.press("label:Select row >> nth=0");
  await app.waitFor("1 of 5 row(s) selected.");
  await app.press("label:Select row >> nth=2");
  await app.waitFor("2 of 5 row(s) selected.");
  expect(app.accessibility("label:Select all >> nth=0")?.checked).toBe("mixed");
  await app.press("label:Select all >> nth=0");
  await app.waitFor("5 of 5 row(s) selected.");
  expect(app.accessibility("label:Select all >> nth=0")?.checked).toBe("true");
  await app.press("label:Select all >> nth=0");
  await app.waitFor("0 of 5 row(s) selected.");
  await app.press("label:Select row >> nth=0");
  await app.type("Filter emails...", "carm");
  await app.waitFor("0 of 1 row(s) selected.");
});

test("data-table: Columns hides and shows a column", async () => {
  const app = await page("light");
  expect(app.texts()).toContain("$316.00");
  await openMenu(app, "Columns", "role:menuitemcheckbox >> nth=2");
  await app.press("role:menuitemcheckbox >> nth=2");
  await app.waitFor("$316.00", { state: "gone" });
  await app.waitUntil(() => app.texts().filter((t) => t === "Amount").length === 1);
  await openMenu(app, "Columns", "role:menuitemcheckbox >> nth=2");
  await app.press("role:menuitemcheckbox >> nth=2");
  await app.waitFor("$316.00");
});

test("data-table: Previous and Next page through the rows", async () => {
  const all = await page("light");
  expect(all.enabled("Previous")).toBe(false);
  expect(all.enabled("Next")).toBe(false);

  const app = await page("light", { pageSize: "2" });
  expect(emails(app.texts())).toEqual(["ken99@example.com", "abe45@example.com"]);
  expect(app.enabled("Previous")).toBe(false);
  await app.press("Next");
  await app.waitFor("monserrat44@example.com");
  await app.press("Next");
  await app.waitFor("carmella@example.com");
  expect(app.enabled("Next")).toBe(false);
  await app.press("Previous");
  await app.waitFor("silas22@example.com");
  expect(app.enabled("Previous")).toBe(true);
});

test("data-table: a row's actions menu opens", async () => {
  const app = await page("light");
  await openMenu(app, "id:actions-m5gr84i9", "Copy payment ID");
  expect(app.texts()).toContain("View payment details");
  await app.press("View customer");
  await app.waitFor("Copy payment ID", { state: "gone" });
});

const scrolling = async () => {
  const app = await page("light");
  await app.scroll("0 of 5 row(s) selected.", 600);
  await app.waitFor("0 of 10000 row(s) selected.");
  return app;
};

const TABLE = "label:Invoices >> ";

const invoices = (texts: string[]) => texts.filter((t) => t.startsWith("INV-"));

test("data-table: 10,000 rows make only the ones in view", async () => {
  const app = await scrolling();
  const shown = invoices(app.texts());
  expect(shown).toContain("INV-00003");
  expect(shown.length).toBeLessThan(40);
});

test("data-table: a press on a sortable title sorts up, then down", async () => {
  const app = await scrolling();
  const sorted = (title: string) => app.accessibility(`${TABLE}role:button[${title}]`)?.value;
  await app.press(`${TABLE}role:button[Customer]`);
  await app.waitUntil(() => sorted("Customer") === "sorted ascending");
  expect(app.texts()).not.toContain("Olivia Martin");
  await app.wait(600);
  await app.press(`${TABLE}role:button[Customer]`);
  await app.waitUntil(() => sorted("Customer") === "sorted descending");
  expect(app.texts()).toContain("William Kim");
});

test("data-table: a drag of a column's edge resizes it", async () => {
  const app = await scrolling();
  const status = () => app.layout(`${TABLE}text:Status`)!.x;
  const before = status();
  await app.drag("id:resize:customer", { x: 60, y: 0 });
  await app.waitUntil(() => Math.abs(status() - before - 60) < 2);
});

test("data-table: checkboxes select rows of the long table, some and all", async () => {
  const app = await scrolling();
  await app.press(`${TABLE}label:Select row >> nth=0`);
  await app.waitFor("1 of 10000 row(s) selected.");
  expect(app.accessibility(`${TABLE}label:Select all`)?.checked).toBe("mixed");
  await app.press(`${TABLE}label:Select all`);
  await app.waitFor("10000 of 10000 row(s) selected.");
});

for (const scheme of ["light", "dark"] as const) {
  test(`data-table: screenshot (${scheme})`, async () => {
    const app = await page(scheme);
    await app.press("label:Select row >> nth=1");
    await app.waitFor("1 of 5 row(s) selected.");
    await app.wait(300);
    await openMenu(app, "Columns", "role:menuitemcheckbox >> nth=2");
    await app.wait(300);
    await app.screenshot(`../../screenshots/data-table-${scheme}.png`);
  });
}
