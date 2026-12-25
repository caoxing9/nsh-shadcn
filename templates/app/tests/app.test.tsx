// The app, driven through its UI. `nsh test` runs it headless.
import { expect, open, test } from "nsh/test";

const app = (width = 1024) => open("..", { width, height: 720 });

test("a task added and checked shows in Home's numbers", async () => {
  const ui = await app();
  await ui.press("Go to tasks");
  await ui.type("label:New task", "Ship it");
  await ui.press("role:button[Add]");
  await ui.waitFor("text:Ship it");
  await ui.press("role:checkbox[Ship it]");
  await ui.press("role:button[Home]");
  await ui.waitFor("text:3");
  expect(ui.shows("text:1")).toBe(true);
});

test("a deleted task goes, with a toast", async () => {
  const ui = await app();
  await ui.press("role:button[Tasks]");
  await ui.press("role:button[Delete Add a page]");
  await ui.waitFor("Task deleted");
  expect(ui.shows("text:Add a page")).toBe(false);
});

test("the settings change the mode and the color", async () => {
  const ui = await app();
  await ui.press("role:button[Settings]");
  await ui.press("text:Neutral");
  await ui.press("text:Blue");
  await ui.waitFor("text:Neutral", { state: "gone" });
  expect(ui.shows("text:Blue")).toBe(true);
});

test("on a phone the sidebar is a sheet that goes once a page is chosen", async () => {
  const ui = await app(390);
  expect(ui.shows("role:button[Tasks]")).toBe(false);
  await ui.press("role:button[Toggle Sidebar]");
  await ui.press("role:button[Tasks]");
  await ui.waitFor("text:Read src/lib.rs");
  await ui.waitFor("role:button[Settings]", { state: "gone" });
});
