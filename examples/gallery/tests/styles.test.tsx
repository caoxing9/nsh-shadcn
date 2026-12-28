import { expect, open, test } from "nsh/test";

const STYLES = ["vega", "nova", "maia", "lyra", "mira", "luma", "rhea", "sera"] as const;

type Scheme = "light" | "dark";

const page = (style: string, colorScheme: Scheme = "light") =>
  open("..", { width: 880, height: 640, colorScheme, storage: { page: "styles", bare: "1", style } });

for (const style of STYLES) {
  for (const scheme of ["light", "dark"] as const) {
    test(`styles: ${style} (${scheme})`, async () => {
      const app = await page(style, scheme);
      await app.screenshot(`../../screenshots/styles-${style}-${scheme}.png`);
    });
  }
}

const POPUPS = [
  { style: "nova", menu: "Menu", item: "Settings" },
  { style: "sera", menu: "MENU", item: "SETTINGS" },
] as const;

for (const { style, menu, item } of POPUPS) {
  for (const scheme of ["light", "dark"] as const) {
    test(`styles: the menu in ${style} (${scheme})`, async () => {
      const app = await page(style, scheme);
      await app.press(menu);
      await app.waitFor(item);
      await app.wait(300);
      await app.screenshot(`../../screenshots/styles-${style}-menu-${scheme}.png`);
    });

    test(`styles: the dialog in ${style} (${scheme})`, async () => {
      const app = await page(style, scheme);
      await app.press("Dialog");
      await app.waitFor("Edit profile");
      await app.wait(300);
      await app.screenshot(`../../screenshots/styles-${style}-dialog-${scheme}.png`);
    });
  }
}

test("styles: a style picked while the app runs redraws what is on screen", async () => {
  const app = await open("..", { width: 1080, height: 720, storage: { page: "styles" } });
  const height = () => app.layout("role:button[Deploy]")?.height;
  await app.waitFor("Deploy");
  expect(height()).toBe(36);
  await app.press("label:Style");
  await app.waitFor("Nova");
  await app.wait(300);
  await app.press("Nova");
  await app.waitUntil(() => height() === 32);
  await app.press("label:Style");
  await app.waitFor("Sera");
  await app.wait(300);
  await app.press("Sera");
  await app.waitUntil(() => height() === 40);
});
