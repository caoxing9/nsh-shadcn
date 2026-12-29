import { test } from "nsh/test";

import { openBlock, screenshotPath } from "./open-block";

const AS_OPENED = [
  "dashboard-01",
  "login-01",
  "login-02",
  "login-03",
  "login-04",
  "login-05",
  "sidebar-11",
  "sidebar-12",
  "sidebar-13",
  "sidebar-14",
  "signup-01",
  "signup-02",
  "signup-03",
  "signup-04",
  "signup-05",
];

for (const scheme of ["light", "dark"] as const) {
  for (const id of AS_OPENED) {
    test(`${id}: screenshot (${scheme})`, async () => {
      const app = await openBlock(id, scheme);
      await app.screenshot(screenshotPath(id, scheme));
    });
  }

  test(`dashboard-01: screenshot of its table (${scheme})`, async () => {
    const app = await openBlock("dashboard-01", scheme);
    await app.scroll("page", 2000);
    await app.screenshot(screenshotPath("dashboard-01-table", scheme));
  });

  test(`dashboard-01: screenshot of a section's drawer (${scheme})`, async () => {
    const app = await openBlock("dashboard-01", scheme);
    await app.scroll("page", 2000);
    await app.press("role:button[Cover page]");
    await app.waitFor("text:Submit");
    await app.wait(700);
    await app.screenshot(screenshotPath("dashboard-01-section", scheme));
  });

  test(`sidebar-07: screenshot with the user menu open (${scheme})`, async () => {
    const app = await openBlock("sidebar-07", scheme);
    await app.press("text:m@example.com");
    await app.waitFor("text:Log out");
    await app.screenshot(screenshotPath("sidebar-07", scheme));
  });
}
