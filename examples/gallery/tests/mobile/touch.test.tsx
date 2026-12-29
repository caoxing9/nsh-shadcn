import { expect, test } from "nsh/test";
import { bottomOf, openFrom, phone, TOUCH_TARGET } from "./phone";

const LISTS = [
  { page: "dropdown-menu", role: "menuitem", trigger: "text:Open", item: "Profile", last: "Log out" },
  { page: "menubar", role: "menuitem", trigger: "File", item: "New Tab", last: "Print..." },
  { page: "select", role: "option", trigger: "label:Fruit", item: "Apple", last: "Pineapple" },
  { page: "combobox", role: "option", trigger: "label:Framework", item: "Next.js", last: "Astro" },
  { page: "native-select", role: "option", trigger: "label:Status", item: "Todo", last: "Cancelled" },
];

for (const { page, role, trigger, item, last } of LISTS) {
  test(`${page} opens a sheet with rows a finger can hit`, async () => {
    const { app, safe } = await openFrom(page, trigger, item);
    const row = app.layout(`role:${role}[/^${item}/]`);
    expect(row.width).toBeGreaterThan(safe.width - 32);
    expect(row.height).toBeGreaterThanOrEqual(TOUCH_TARGET);
    expect(bottomOf(app, last)).toBeLessThanOrEqual(safe.bottom);
    await app.press(item);
    await app.waitFor(last, { state: "gone" });
  });
}

for (const { page, control } of [
  { page: "checkbox", control: "role:checkbox >> nth=0" },
  { page: "switch", control: "role:switch >> nth=0" },
]) {
  test(`a tap beside a ${page} changes it`, async () => {
    const app = await phone(page);
    const before = app.accessibility(control)!.checked;
    await app.press(control, { position: { x: 8, y: -6 } });
    await app.wait(300);
    expect(app.accessibility(control)!.checked).not.toBe(before);
  });
}
