// Data Table (the basics family's page): behavior, and screenshots in light
// and dark, drawn by macOS (`nsh test --target macos`), with the "Columns"
// menu open, to compare with shadcn/ui's own (`reference/data-table-{light,dark}.png`,
// `reference/compare.html?c=data-table`). Paths are relative to examples/gallery.
import { expect, open, test } from "nsh/test";

const page = (colorScheme: "light" | "dark", storage: Record<string, string> = {}) =>
  open("..", {
    width: 880,
    height: 640,
    colorScheme,
    storage: { page: "data-table", bare: "1", ...storage },
  });

// Opens a menu: presses `trigger` until `probe` shows (a press as the
// window opens is at times taken by macOS bringing it to the front).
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

// The cells are `lowercase`, as shadcn's: "Abe45@example.com" reads "abe45@example.com".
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
  await app.press("label:Select all");
  await app.waitFor("5 of 5 row(s) selected.");
  await app.press("label:Select all");
  await app.waitFor("0 of 5 row(s) selected.");
  // The filter counts the selected rows it keeps.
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
  expect(app.texts()).not.toContain("Amount");
  await openMenu(app, "Columns", "role:menuitemcheckbox >> nth=2");
  await app.press("role:menuitemcheckbox >> nth=2");
  await app.waitFor("$316.00");
});

test("data-table: Previous and Next page through the rows", async () => {
  // TanStack's 10 rows a page show all five, both buttons disabled.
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
