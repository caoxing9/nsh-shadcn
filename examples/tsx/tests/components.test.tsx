import { expect, open, test } from "nsh/test";

const ids = [
  "accordion",
  "alert-dialog",
  "alert",
  "aspect-ratio",
  "attachment",
  "avatar",
  "badge",
  "breadcrumb",
  "bubble",
  "button-group",
  "button",
  "calendar",
  "card",
  "carousel",
  "chart",
  "checkbox",
  "code-block",
  "collapsible",
  "combobox",
  "command",
  "context-menu",
  "data-table",
  "date-picker",
  "dialog",
  "direction",
  "drawer",
  "dropdown-menu",
  "empty",
  "field",
  "glass",
  "hover-card",
  "input-group",
  "input-otp",
  "input",
  "item",
  "kbd",
  "label",
  "markdown",
  "marker",
  "menubar",
  "message-scroller",
  "message",
  "native-select",
  "navigation-menu",
  "pagination",
  "popover",
  "progress",
  "questionnaire",
  "radio-group",
  "resizable",
  "scroll-area",
  "select",
  "separator",
  "sheet",
  "sidebar",
  "skeleton",
  "slider",
  "sonner",
  "spinner",
  "switch",
  "table",
  "tabs",
  "textarea",
  "toggle-group",
  "toggle",
  "tooltip",
  "trace",
  "typography",
];

test("setStyle redraws the components in a style and back", async () => {
  const ui = await open("../Components.tsx", { width: 800, height: 600 });
  const height = () => ui.layout("role:button[Next]")?.height;
  await ui.waitFor("Next");
  expect(height()).toBe(32);
  await ui.press("Nova");
  await ui.waitUntil(() => height() === 28);
  await ui.press("New York");
  await ui.waitUntil(() => height() === 32);
});

test("every example draws", async () => {
  const ui = await open("../Components.tsx", { width: 800, height: 600 });
  for (const id of ids) {
    await ui.waitFor(`Example: ${id}`);
    await ui.screenshot(`shots/${id}.png`).catch((error) => {
      if (!`${error}`.includes("needs a real platform")) throw error;
    });
    await ui.press("Next >> nth=0");
  }
  await ui.waitFor(`Example: ${ids[0]}`);
});

const example = async (id: string, platform?: "macos" | "linux") => {
  const ui = await open("../Components.tsx", { width: 800, height: 600, platform });
  for (let at = 0; at < ids.indexOf(id); at++) await ui.press("Next");
  await ui.waitFor(`Example: ${id}`);
  return ui;
};

test("checkbox: the one over the others is mixed until they agree", async () => {
  const ui = await example("checkbox");
  expect(ui.accessibility("label:All notifications >> nth=0")?.checked).toBe("mixed");
  await ui.press("label:All notifications >> nth=0");
  expect(ui.accessibility("label:Push >> nth=0")?.checked).toBe("true");
  expect(ui.accessibility("label:All notifications >> nth=0")?.checked).toBe("true");
});

test("data-table: titles sort, by two columns with Shift, and rows are selected by id", async () => {
  const ui = await example("data-table");
  const emails = () => ui.texts().filter((t) => t.includes("@example.com"));
  await ui.press("Status");
  expect(emails()).toEqual(["monserrat44@example.com", "ken99@example.com", "abe45@example.com"]);
  await ui.keyboard.down("shift");
  await ui.press("Email");
  await ui.keyboard.up("shift");
  expect(emails()).toEqual(["monserrat44@example.com", "abe45@example.com", "ken99@example.com"]);
  await ui.press("label:Select row >> nth=1");
  await ui.waitFor("1 of 3 row(s) selected.");
  await ui.type("Filter emails...", "abe");
  await ui.waitFor("1 of 1 row(s) selected.");
  expect(ui.accessibility("label:Select row")?.checked).toBe("true");
});

test("field: validate says what is wrong once asked, and follows the value", async () => {
  const ui = await example("field");
  await ui.press("Save");
  await ui.waitFor("Choose a password.");
  await ui.type("label:Password", "short");
  await ui.waitFor("Use at least 8 characters.");
  await ui.type("label:Password", "er-no-more");
  await ui.waitFor("Use at least 8 characters.", { state: "gone" });
});

const panelOf = async (ui: Awaited<ReturnType<typeof example>>, menu: string, item: string) => {
  await ui.press(menu);
  await ui.waitFor(item);
  const color = ui.viewStyle("role:menu")?.backgroundColor;
  await ui.press(item);
  await ui.waitFor(item, { state: "gone" });
  return color;
};

const SOLID = "#ffffffff";
const SEVENTY_PERCENT = "#ffffffb3";
const FORTY_PERCENT = "#ffffff66";

test("glass: menus are solid until setMenuColor, and again after it", async () => {
  const ui = await example("glass", "macos");
  expect(await panelOf(ui, "File", "Share")).toBe(SOLID);
  await ui.press("Translucent menus");
  expect(await panelOf(ui, "File", "Share")).toBe(SEVENTY_PERCENT);
  await ui.press("Solid menus");
  expect(await panelOf(ui, "File", "Share")).toBe(SOLID);
});

test("glass: popupClass restyles the panel of one menu", async () => {
  const ui = await example("glass", "macos");
  expect(await panelOf(ui, "Liquid Glass", "Paste")).toBe(FORTY_PERCENT);
  expect(await panelOf(ui, "File", "Share")).toBe(SOLID);
});

test("glass: menus stay solid on Linux, which draws no blur", async () => {
  const ui = await example("glass", "linux");
  await ui.press("Translucent menus");
  expect(await panelOf(ui, "File", "Share")).toBe(SOLID);
});
