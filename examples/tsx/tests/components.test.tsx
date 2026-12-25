// Every example of components/ draws. With `--target macos` (or another platform) each is also drawn to
// examples/tsx/shots/<id>.png, to look at (not committed).
import { open, test } from "nsh/test";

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
  "marker",
  "menubar",
  "message-scroller",
  "message",
  "native-select",
  "navigation-menu",
  "pagination",
  "popover",
  "progress",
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
  "typography",
];

test("every example draws", async () => {
  const ui = await open("../Components.tsx", { width: 800, height: 600 });
  for (const id of ids) {
    await ui.waitFor(`Example: ${id}`);
    await ui.screenshot(`shots/${id}.png`).catch((error) => {
      // Headless draws nothing: there the examples only have to run.
      if (!`${error}`.includes("needs a real platform")) throw error;
    });
    await ui.press("Next");
  }
  // Past the last one it starts again: the list above has them all.
  await ui.waitFor(`Example: ${ids[0]}`);
});
