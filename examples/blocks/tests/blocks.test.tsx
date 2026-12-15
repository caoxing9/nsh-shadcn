// The blocks: behavior, and screenshots of each in light and dark, drawn
// by macOS (`nsh test --target macos`), to compare with shadcn/ui's own
// (`reference/blocks/<id>-{light,dark}.png`,
// `reference/compare.html?c=blocks/<id>`). Paths are relative to
// examples/blocks, where `nsh test` runs.
import { expect, open, test } from "nsh/test";

const block = (id: string, colorScheme: "light" | "dark") =>
  open("..", { width: 1280, height: 800, colorScheme, storage: { block: id } });

test("login-01: the fields take what is typed", async () => {
  const app = await block("login-01", "light");
  expect(app.texts()).toContain("Login to your account");
  await app.type("text:m@example.com", "ada@example.com");
  expect(app.value("role:group[Email]")).toBe("ada@example.com");
  await app.type("role:group[/^Password/]", "hunter2");
  expect(app.value("role:group[/^Password/]")).toBe("hunter2");
  expect(app.enabled("role:button[Login]")).toBe(true);
  expect(app.enabled("role:button[Login with Google]")).toBe(true);
  expect(app.shows("role:link[Forgot your password?]")).toBe(true);
});

// The sidebar's trigger in the header (the rail, along the sidebar's edge,
// says "Toggle Sidebar" too, and comes first).
const trigger = "role:button[Toggle Sidebar] >> nth=1";

test("sidebar-07: the trigger collapses the sidebar to its icons and opens it again", async () => {
  const app = await block("sidebar-07", "light");
  // Open: the header starts at the 256-point sidebar's edge, 64 high.
  expect(app.layout("text:Build Your Application")!.x).toBeGreaterThan(300);
  expect(app.layout(trigger)!.y).toBe(18);
  expect(app.shows("text:Design Engineering")).toBe(true);
  expect(app.shows("text:Platform")).toBe(true);
  await app.press(trigger);
  // Collapsed to its 48-point icons: the labels, projects and sub-pages
  // are gone and the header is 48 points high.
  expect(app.layout("text:Build Your Application")!.x).toBeLessThan(150);
  expect(app.layout(trigger)!.y).toBe(10);
  expect(app.shows("text:Design Engineering")).toBe(false);
  expect(app.shows("text:History")).toBe(false);
  expect(app.shows("text:Enterprise")).toBe(false);
  await app.press(trigger);
  expect(app.layout("text:Build Your Application")!.x).toBeGreaterThan(300);
  expect(app.shows("text:Design Engineering")).toBe(true);
});

test("sidebar-07: mod+b collapses it too", async () => {
  const app = await block("sidebar-07", "light");
  await app.keyboard.press("mod+b");
  expect(app.shows("text:Design Engineering")).toBe(false);
  await app.keyboard.press("mod+b");
  expect(app.shows("text:Design Engineering")).toBe(true);
});

test("sidebar-07: the sections open and close their pages", async () => {
  const app = await block("sidebar-07", "light");
  expect(app.shows("text:History")).toBe(true);
  expect(app.shows("text:Genesis")).toBe(false);
  await app.press("text:Models");
  expect(app.shows("text:Genesis")).toBe(true);
  await app.press("text:Playground");
  expect(app.shows("text:History")).toBe(false);
});

test("sidebar-07: the team switcher switches the team", async () => {
  const app = await block("sidebar-07", "light");
  expect(app.texts()).toContain("Enterprise");
  await app.press("text:Acme Inc");
  await app.waitFor("text:Add team");
  await app.press("text:Evil Corp.");
  await app.waitFor("text:Add team", { state: "gone" });
  expect(app.texts()).toContain("Free");
  expect(app.texts()).not.toContain("Enterprise");
});

test("sidebar-07: a project's action opens its menu", async () => {
  const app = await block("sidebar-07", "light");
  // The first "More" is the first project's action (the last, the
  // "More" button under the projects).
  const action = "label:More >> nth=0";
  expect(app.viewStyle(action)!.opacity).toBe(0);
  await app.hover("text:Design Engineering");
  await app.press(action);
  await app.waitFor("text:View Project");
  expect(app.texts()).toContain("Delete Project");
  await app.press("text:Share Project");
  await app.waitFor("text:View Project", { state: "gone" });
});

test("sidebar-07: the user menu opens from the footer", async () => {
  const app = await block("sidebar-07", "light");
  expect(app.shows("text:Log out")).toBe(false);
  await app.press("text:m@example.com");
  await app.waitFor("text:Log out");
  expect(app.texts()).toContain("Upgrade to Pro");
  await app.press("text:Account");
  await app.waitFor("text:Log out", { state: "gone" });
});

const shots: Record<string, (app: any) => Promise<void>> = {
  "login-01": async () => {},
  "sidebar-07": async (app) => {
    await app.press("text:m@example.com");
    await app.waitFor("text:Log out");
  },
};

for (const [id, prepare] of Object.entries(shots)) {
  for (const scheme of ["light", "dark"] as const) {
    test(`${id}: screenshot (${scheme})`, async () => {
      const app = await block(id, scheme);
      await prepare(app);
      await app.screenshot(`../../screenshots/blocks/${id}-${scheme}.png`);
    });
  }
}
