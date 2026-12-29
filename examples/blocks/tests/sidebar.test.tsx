import { expect, test } from "nsh/test";

import { openBlock } from "./open-block";

const trigger = "role:button[Toggle Sidebar] >> nth=1";

test("sidebar-collapsible: the trigger collapses the sidebar to its icons and opens it again", async () => {
  const app = await openBlock("sidebar-collapsible");
  expect(app.layout("text:Build Your Application")!.x).toBeGreaterThan(300);
  expect(app.layout(trigger)!.y).toBe(18);
  expect(app.shows("text:Design Engineering")).toBe(true);
  expect(app.shows("text:Platform")).toBe(true);
  await app.press(trigger);
  expect(app.layout("text:Build Your Application")!.x).toBeLessThan(150);
  expect(app.layout(trigger)!.y).toBe(10);
  expect(app.shows("text:Design Engineering")).toBe(false);
  expect(app.shows("text:History")).toBe(false);
  expect(app.shows("text:Enterprise")).toBe(false);
  await app.press(trigger);
  expect(app.layout("text:Build Your Application")!.x).toBeGreaterThan(300);
  expect(app.shows("text:Design Engineering")).toBe(true);
});

test("sidebar-collapsible: mod+b collapses it too", async () => {
  const app = await openBlock("sidebar-collapsible");
  await app.keyboard.press("mod+b");
  expect(app.shows("text:Design Engineering")).toBe(false);
  await app.keyboard.press("mod+b");
  expect(app.shows("text:Design Engineering")).toBe(true);
});

test("sidebar-collapsible: the sections open and close their pages", async () => {
  const app = await openBlock("sidebar-collapsible");
  expect(app.shows("text:History")).toBe(true);
  expect(app.shows("text:Genesis")).toBe(false);
  await app.press("text:Models");
  expect(app.shows("text:Genesis")).toBe(true);
  await app.press("text:Playground");
  expect(app.shows("text:History")).toBe(false);
});

test("sidebar-collapsible: the team switcher switches the team", async () => {
  const app = await openBlock("sidebar-collapsible");
  expect(app.texts()).toContain("Enterprise");
  await app.press("text:Acme Inc");
  await app.waitFor("text:Add team");
  await app.press("text:Evil Corp.");
  await app.waitFor("text:Add team", { state: "gone" });
  expect(app.texts()).toContain("Free");
  expect(app.texts()).not.toContain("Enterprise");
});

test("sidebar-collapsible: a project's action opens its menu", async () => {
  const app = await openBlock("sidebar-collapsible");
  const action = "label:More >> nth=0";
  expect(app.viewStyle(action)!.opacity).toBe(0);
  await app.hover("text:Design Engineering");
  await app.press(action);
  await app.waitFor("text:View Project");
  expect(app.texts()).toContain("Delete Project");
  await app.press("text:Share Project");
  await app.waitFor("text:View Project", { state: "gone" });
});

test("sidebar-collapsible: the user menu opens from the footer", async () => {
  const app = await openBlock("sidebar-collapsible");
  expect(app.shows("text:Log out")).toBe(false);
  await app.press("text:m@example.com");
  await app.waitFor("text:Log out");
  expect(app.texts()).toContain("Upgrade to Pro");
  await app.press("text:Account");
  await app.waitFor("text:Log out", { state: "gone" });
});

test("sidebar-file-tree: a folder opens and closes", async () => {
  const app = await openBlock("sidebar-file-tree");
  expect(app.shows("text:card.tsx")).toBe(true);
  expect(app.shows("text:util.ts")).toBe(false);
  await app.press("text:lib");
  expect(app.shows("text:util.ts")).toBe(true);
  await app.press("text:ui >> nth=0");
  expect(app.shows("text:card.tsx")).toBe(false);
});

test("sidebar-calendar: the groups open and the calendar turns its pages", async () => {
  const app = await openBlock("sidebar-calendar");
  expect(app.shows("text:Personal")).toBe(true);
  expect(app.shows("text:Holidays")).toBe(false);
  await app.press("text:Favorites");
  expect(app.shows("text:Holidays")).toBe(true);
  await app.press("text:My Calendars");
  expect(app.shows("text:Personal")).toBe(false);
  expect(app.texts()).not.toContain("November");
  await app.press("role:button[/next/i]");
  expect(app.texts()).toContain("November");
});

test("settings-dialog: the dialog closes and opens again", async () => {
  const app = await openBlock("settings-dialog");
  await app.waitFor("text:Notifications");
  await app.press("role:button[Close]");
  await app.waitFor("text:Notifications", { state: "gone" });
  await app.press("text:Open Dialog");
  await app.waitFor("text:Privacy & visibility");
});

test("sidebar-right: the sidebar on the right leaves its room to the page", async () => {
  const app = await openBlock("sidebar-right");
  const toggle = "role:button[Toggle Sidebar] >> nth=0";
  const open = app.layout(toggle)!.x;
  await app.press(toggle);
  await app.waitUntil(() => app.layout(toggle)!.x > open + 200);
  await app.press(toggle);
  await app.waitUntil(() => app.layout(toggle)!.x === open);
  expect(app.shows("text:Table of Contents")).toBe(true);
});
