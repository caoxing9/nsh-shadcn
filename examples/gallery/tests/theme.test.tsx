// Theming: the picker beside "Toggle theme" (`nsh_shadcn::theme`) redraws the
// components with shadcn's base colors, accents and radii, in both
// appearances (`nsh test --target macos tests/theme.test.tsx`, from
// examples/gallery).
import { expect, open, test } from "nsh/test";

// The gallery with its sidebar: the picker is left out of the bare pages.
const gallery = (colorScheme: "light" | "dark") =>
  open("..", { width: 1080, height: 720, colorScheme, storage: { page: "button" } });

// The fill of the button page's "Send" button (a default button: `bg-primary`).
const primary = (app: Awaited<ReturnType<typeof gallery>>) =>
  app.viewStyle("role:button[Send]")?.backgroundColor;

// Opens the picker labeled `picker` and chooses `item`, once the list has
// opened (150 ms). On a machine whose windows other apps keep taking the
// focus from, a press on the trigger may only bring the window forward:
// press it again then.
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
  // The list closes (150 ms) before the next step looks at the page.
  await app.wait(300);
};

test("theme: a base color and an accent redraw the components", async () => {
  const app = await gallery("light");
  const neutral = primary(app);
  // shadcn's neutral `--primary`, oklch(0.205 0 0).
  expect(neutral).toBe("#171717ff");

  await choose(app, "Base color", "Slate");
  await app.waitUntil(() => primary(app) !== neutral);
  const slate = primary(app);
  // shadcn's slate `--primary`, oklch(0.208 0.042 265.755): bluish, not gray.
  expect(slate).toBe("#0f172bff");

  await choose(app, "Accent", "Blue");
  await app.waitUntil(() => primary(app) !== slate);
  const blue = primary(app);
  // shadcn's blue `--primary`, oklch(0.488 0.243 264.376).
  expect(blue).toBe("#1447e6ff");

  // The theme has both appearances: the dark one follows at once.
  await app.setColorScheme("dark");
  await app.waitUntil(() => primary(app) !== blue);
  // shadcn's blue dark `--primary`, oklch(0.424 0.199 265.638).
  expect(primary(app)).toBe("#193cb8ff");

  // Back to the default: shadcn's neutral, drawn as before.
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
  await app.waitUntil(() => primary(app) === "#18181bff"); // zinc-900
  // Another page's header shows the same theme.
  await app.press("Badge");
  await app.waitFor("Large (0.875rem)");
  expect(app.texts()).toContain("Zinc");
  expect(app.texts()).not.toContain("Medium (0.625rem)");
});
