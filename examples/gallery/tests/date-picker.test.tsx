// Date Picker (shadcn's Popover + Calendar composition, on the layout
// family's page): picking a date, a range and a preset shows it on the
// trigger; screenshots in light and dark with the range picker open, drawn
// by macOS (`nsh test --target macos`), to compare with shadcn/ui's own
// (`reference/date-picker-{light,dark}.png`,
// `reference/compare.html?c=date-picker`). Paths are relative to
// examples/gallery.
import { expect, open, test } from "nsh/test";
import type { App } from "nsh/test";

const page = (colorScheme: "light" | "dark") =>
  open("..", { width: 880, height: 640, colorScheme, storage: { page: "date-picker", bare: "1" } });

const MONTHS = [
  "January", "February", "March", "April", "May", "June",
  "July", "August", "September", "October", "November", "December",
];

/// date-fns' `PPP`, as the trigger shows a date: "December 15th, 2026".
const long = (d: Date) => {
  const day = d.getDate();
  const suffix = day % 100 >= 11 && day % 100 <= 13 ? "th" : ["th", "st", "nd", "rd"][day % 10] ?? "th";
  return `${MONTHS[d.getMonth()]} ${day}${suffix}, ${d.getFullYear()}`;
};

/// A day's accessibility label: its ISO date.
const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/// Escape closes the open popover (shadcn's stays open on a pick). Each
/// test closes the one it opened: one left open closes the next test's
/// popover as it opens.
const closePopover = async (app: App) => {
  await app.keyboard.press("escape");
  await app.waitFor("Su", { state: "gone" });
};

test("date-picker: a day picked in the popover shows on the trigger", async () => {
  const app = await page("light");
  expect(app.texts()).not.toContain("Su");
  await app.press("Pick a date >> nth=0");
  await app.waitFor("Su");
  const now = new Date();
  const day = new Date(now.getFullYear(), now.getMonth(), 15);
  await app.press(`label:${iso(day)}`);
  await app.waitFor(long(day));
  await closePopover(app);
  expect(app.texts()).toContain(long(day));
});

test("date-picker: the range picker opens on its range and picks a new one", async () => {
  const app = await page("light");
  await app.press("Jan 20, 2022 - Feb 09, 2022");
  await app.waitFor("January 2022");
  expect(app.texts()).toContain("February 2022");
  // January's days only: February's first week shows January 30 and 31.
  await app.press("label:2022-01-24");
  await app.press("label:2022-01-28");
  await app.waitFor("Jan 24, 2022 - Jan 28, 2022");
  await closePopover(app);
});

test("date-picker: a preset picks a day from today", async () => {
  const app = await page("light");
  await app.press("Pick a date >> nth=1");
  await app.waitFor("Su");
  await app.press("Select");
  await app.waitFor("Tomorrow");
  await app.press("Tomorrow");
  const now = new Date();
  // The gallery counts the days from today in UTC.
  const tomorrow = new Date(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate() + 1);
  await app.waitFor(long(tomorrow));
  await closePopover(app);
});

for (const scheme of ["light", "dark"] as const) {
  test(`date-picker: screenshot (${scheme})`, async () => {
    const app = await page(scheme);
    await app.press("Jan 20, 2022 - Feb 09, 2022");
    await app.waitFor("January 2022");
    // The pointer leaves the trigger it pressed, for the popover's caption
    // (no hover look), as a still screenshot of shadcn's has no pointer.
    await app.hover("January 2022");
    await app.wait(700);
    expect(app.shows("text:January 2022")).toBe(true);
    await app.screenshot(`../../screenshots/date-picker-${scheme}.png`);
    await closePopover(app);
  });
}
