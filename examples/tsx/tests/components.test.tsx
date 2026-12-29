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
