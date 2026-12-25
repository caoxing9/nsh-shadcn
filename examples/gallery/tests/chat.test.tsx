import { expect, open, test } from "nsh/test";

const page = (id: string, colorScheme: "light" | "dark") =>
  open("..", { width: 880, height: 640, colorScheme, storage: { page: id, bare: "1" } });

const PAGES = ["message", "message-scroller", "bubble", "attachment", "marker", "direction"];

test("message: a conversation with a footer, reactions and a marker", async () => {
  const app = await page("message", "light");
  expect(app.texts()).toContain("Deploying to prod real quick.");
  expect(app.texts()).toContain("Delivered");
  expect(app.texts()).toContain("sales-dashboard.pdf");
  expect(app.shows("label:Reactions: thumbs up")).toBe(true);
  const mine = app.layout("text:Deploying to prod real quick.")!;
  const yours = app.layout("text:It's 4:55 PM. On a Friday.")!;
  expect(mine.x + mine.width).toBeGreaterThan(yours.x + yours.width + 100);
  await app.press("label:Download");
});

test("message-scroller: opens at the end, anchors a new turn, scrolls back to the end", async () => {
  const app = await page("message-scroller", "light");
  await app.wait(300);
  const viewport = app.layout("label:Messages")!;
  const bottom = viewport.y + viewport.height;
  const last = app.layout("text:MessageScrollerItem fixes that with turn anchoring. Set scrollAnchor on the turn that should settle near the top instead of blindly snapping to the document bottom.")!;
  expect(last.y + last.height).toBeLessThanOrEqual(bottom + 1);
  expect(app.enabled("label:Scroll to end")).toBe(false);

  await app.press("label:Send");
  await app.wait(300);
  const question = "text:And if they've scrolled up to re-read an older answer? I don't want to yank them back down.";
  const asked = app.layout(question)!;
  expect(asked.y - viewport.y).toBeGreaterThan(64);
  expect(asked.y - viewport.y).toBeLessThan(64 + 40);
  expect(app.enabled("label:Scroll to end")).toBe(false);

  await app.press("label:Send");
  await app.wait(1500);
  expect(Math.abs(app.layout(question)!.y - asked.y)).toBeLessThan(1);
  expect(app.texts().some((t) => t.startsWith("You won't."))).toBe(true);

  await app.scroll("label:Messages", -400);
  await app.wait(300);
  expect(app.enabled("label:Scroll to end")).toBe(true);
  await app.press("label:Scroll to end");
  await app.wait(800);
  expect(app.enabled("label:Scroll to end")).toBe(false);
  const reply = app.layout("text:You won't. Auto-scroll only runs when the viewport is already pinned to the bottom, so scrolling up is a deliberate opt-out. When there is content they haven't seen yet, MessageScrollerButton appears at the bottom of the viewport.")!;
  expect(reply.y + reply.height).toBeLessThanOrEqual(bottom + 1);

  await app.press("label:Send");
  await app.wait(300);
  await app.press("label:Send");
  const longReply = () => {
    const text = app.texts().find((t) => t.startsWith("MessageScrollerContent is a live region"));
    return text === undefined ? null : app.layout("text:" + text);
  };
  await app.waitUntil(
    () => {
      const [long, now] = [longReply(), app.layout("label:Messages")!];
      return long !== null && long.y + long.height > now.y + now.height - 40;
    },
    { timeout: 15000 },
  );
  await app.wait(300);
  let reading = longReply();
  await app.waitUntil(() => reading !== null || (reading = longReply()) !== null);
  const long = reading!;
  const now = app.layout("label:Messages")!;
  expect(long.y + long.height).toBeLessThanOrEqual(now.y + now.height + 1);
  expect(long.y + long.height).toBeGreaterThan(now.y + now.height - 40);
  expect(app.enabled("label:Scroll to end")).toBe(false);
});

test("bubble: a pressable content takes presses", async () => {
  const app = await page("bubble", "light");
  await app.press("I forgot my password");
  expect(app.texts()).toContain("Quick replies: 1");
});

test("marker: link and button markers take presses", async () => {
  const app = await page("marker", "light");
  await app.press("View the pull request");
  await app.press("Revert this change");
  expect(app.texts()).toContain("Pressed: 2");
});

test("direction: the provider lays its content out right to left", async () => {
  const app = await page("direction", "light");
  const ltr = app.layout("text:Can you summarize the release notes?")!;
  const rtl = app.layout("text:هل يمكنك تلخيص ملاحظات الإصدار؟")!;
  const ltrAvatar = app.layout("text:Sure. Three fixes and one new feature.")!;
  expect(ltr.x).toBeGreaterThan(ltrAvatar.x);
  const rtlReply = app.layout("text:بالتأكيد. ثلاثة إصلاحات وميزة جديدة.")!;
  expect(rtl.x + rtl.width).toBeLessThan(rtlReply.x + rtlReply.width);
});

for (const id of PAGES) {
  for (const scheme of ["light", "dark"] as const) {
    test(`${id}: screenshot (${scheme})`, async () => {
      const app = await page(id, scheme);
      await app.wait(300);
      await app.screenshot(`../../screenshots/${id}-${scheme}.png`);
    });
  }
}
