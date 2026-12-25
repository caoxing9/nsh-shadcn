import { expect, open, test } from "nsh/test";

const gallery = (colorScheme: "light" | "dark") =>
  open("..", { width: 1080, height: 720, colorScheme, storage: { page: "button" } });

const primary = (app: Awaited<ReturnType<typeof gallery>>) =>
  app.viewStyle("role:button[Send]")?.backgroundColor;

const choose = async (app: Awaited<ReturnType<typeof gallery>>, picker: string, item: string) => {
  for (let tries = 1; ; tries++) {
    await app.press(`label:${picker}`);
    try {
      await app.waitFor(item, { timeout: 2000 });
      await app.wait(300);
      await app.press(item);
      break;
    } catch (e) {
      if (tries === 3) throw e;
      await app.keyboard.press("escape").catch(() => {});
      await app.wait(300);
    }
  }
  await app.wait(300);
};

test("theme: a base color and an accent redraw the components", async () => {
  const app = await gallery("light");
  const neutral = primary(app);
  expect(neutral).toBe("#171717ff");

  await choose(app, "Base color", "Slate");
  await app.waitUntil(() => primary(app) !== neutral);
  const slate = primary(app);
  expect(slate).toBe("#0f172bff");

  await choose(app, "Accent", "Blue");
  await app.waitUntil(() => primary(app) !== slate);
  const blue = primary(app);
  expect(blue).toBe("#1447e6ff");

  await app.setColorScheme("dark");
  await app.waitUntil(() => primary(app) !== blue);
  expect(primary(app)).toBe("#193cb8ff");

  await choose(app, "Accent", "No accent");
  await choose(app, "Base color", "Neutral");
  await app.setColorScheme("light");
  await app.waitUntil(() => primary(app) === neutral);
});

test("theme: the theme picked stays from page to page", async () => {
  const app = await gallery("light");
  expect(app.texts()).toContain("Medium (0.625rem)");
  await choose(app, "Radius", "Large (0.875rem)");
  await choose(app, "Base color", "Zinc");
  await app.waitUntil(() => primary(app) === "#18181bff");
  await app.press("Badge");
  await app.waitFor("Large (0.875rem)");
  expect(app.texts()).toContain("Zinc");
  expect(app.texts()).not.toContain("Medium (0.625rem)");
});
