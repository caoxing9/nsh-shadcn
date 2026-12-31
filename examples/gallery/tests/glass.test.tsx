import { open, test } from "nsh/test";

type Scheme = "light" | "dark";

const FILLS = [
  { fill: "solid", tab: "Solid" },
  { fill: "frosted", tab: "Frosted" },
  { fill: "liquid", tab: "Liquid Glass" },
] as const;

const page = async (tab: string, colorScheme: Scheme) => {
  const app = await open("..", { width: 880, height: 640, colorScheme, storage: { page: "glass", bare: "1" } });
  await app.press(tab);
  return app;
};

const POPUPS = [
  { popup: "menu", trigger: "Menu", shown: "Settings" },
  { popup: "select", trigger: "Select a fruit", shown: "Blueberry" },
  { popup: "popover", trigger: "Popover", shown: "Dimensions" },
  { popup: "dialog", trigger: "Dialog", shown: "Edit profile" },
] as const;

for (const { fill, tab } of FILLS) {
  for (const scheme of ["light", "dark"] as const) {
    for (const { popup, trigger, shown } of POPUPS) {
      test(`glass: the ${popup}, ${fill} (${scheme})`, async () => {
        const app = await page(tab, scheme);
        await app.press(trigger);
        await app.waitFor(shown);
        await app.wait(400);
        await app.screenshot(`../../screenshots/glass-${fill}-${popup}-${scheme}.png`);
      });
    }
  }
}
