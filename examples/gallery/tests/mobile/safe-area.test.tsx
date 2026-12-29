import { expect, test } from "nsh/test";
import { bottomOf, openFrom, PAGE_PADDING } from "./phone";

for (const side of ["top", "right", "bottom", "left"]) {
  test(`a sheet on the ${side} keeps its content within the safe area`, async () => {
    const { app, safe } = await openFrom("sheet", side, "Edit profile");
    expect(safe.top).toBeGreaterThan(0);
    expect(app.layout("label:Close").y).toBeGreaterThanOrEqual(safe.top + PAGE_PADDING);
    expect(bottomOf(app, "Save changes")).toBeLessThanOrEqual(safe.bottom - PAGE_PADDING);
    await app.press("label:Close");
    await app.waitFor("Edit profile", { state: "gone" });
  });
}

test("a drawer keeps its content above the home indicator, and a swipe down closes it", async () => {
  const { app, safe } = await openFrom("drawer", "Open Drawer", "Move Goal");
  expect(bottomOf(app, "Cancel")).toBeLessThanOrEqual(safe.bottom - PAGE_PADDING);
  await app.drag("Move Goal", { x: 0, y: 300 });
  await app.waitFor("Move Goal", { state: "gone" });
});

test("a toast stands above the home indicator", async () => {
  const { app, safe } = await openFrom("sonner", "Show Toast", "Event has been created");
  expect(bottomOf(app, "Undo")).toBeLessThanOrEqual(safe.bottom - PAGE_PADDING);
});
