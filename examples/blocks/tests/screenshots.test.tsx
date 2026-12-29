import { test } from "nsh/test";

import { openBlock, screenshotPath } from "./open-block";

const AS_OPENED = [
  "dashboard",
  "login-card",
  "login-split",
  "login-muted",
  "login-photo-card",
  "login-email",
  "sidebar-file-tree",
  "sidebar-calendar",
  "settings-dialog",
  "sidebar-right",
  "signup-card",
  "signup-split",
  "signup-muted",
  "signup-photo-card",
  "signup-email",
];

for (const scheme of ["light", "dark"] as const) {
  for (const id of AS_OPENED) {
    test(`${id}: screenshot (${scheme})`, async () => {
      const app = await openBlock(id, scheme);
      await app.screenshot(screenshotPath(id, scheme));
    });
  }

  test(`dashboard: screenshot of its table (${scheme})`, async () => {
    const app = await openBlock("dashboard", scheme);
    await app.scroll("page", 2000);
    await app.screenshot(screenshotPath("dashboard-table", scheme));
  });

  test(`dashboard: screenshot of a section's drawer (${scheme})`, async () => {
    const app = await openBlock("dashboard", scheme);
    await app.scroll("page", 2000);
    await app.press("role:button[Cover page]");
    await app.waitFor("text:Submit");
    await app.wait(700);
    await app.screenshot(screenshotPath("dashboard-section", scheme));
  });

  test(`sidebar-collapsible: screenshot with the user menu open (${scheme})`, async () => {
    const app = await openBlock("sidebar-collapsible", scheme);
    await app.press("text:m@example.com");
    await app.waitFor("text:Log out");
    await app.screenshot(screenshotPath("sidebar-collapsible", scheme));
  });
}
