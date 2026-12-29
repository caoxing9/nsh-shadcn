import { expect, open, test } from "nsh/test";

const page = (id: string, colorScheme: "light" | "dark") =>
  open("..", { width: 880, height: 640, colorScheme, storage: { page: id, bare: "1" } });

const PAGES = ["message", "message-scroller", "bubble", "attachment", "marker", "trace", "code-block", "markdown", "questionnaire", "direction"];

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

test("trace: a step expands and closes, and a link line takes presses", async () => {
  const app = await page("trace", "light");
  expect(app.texts()).not.toContain("10.18.0");
  await app.press("Ran pnpm --version");
  await app.wait(500);
  expect(app.texts()).toContain("10.18.0");
  await app.press("Ran pnpm --version");
  await app.waitUntil(() => !app.texts().includes("10.18.0"));
  await app.press("pnpm install | pnpm.io");
  await app.press("Edited 3 files");
  expect(app.texts()).toContain("Pressed: 2");
});

test("trace: a long title is cut in its column", async () => {
  const app = await page("trace", "light");
  const title = app.layout("text:Read a file whose very long name does not fit on the line it is on.md")!;
  const short = app.layout("text:Searched the docs")!;
  expect(title.height).toBe(short.height);
  expect(title.width).toBeLessThanOrEqual(384 - 24);
});

test("code-block: copies its code, and says so for two seconds", async () => {
  const app = await page("code-block", "light");
  await app.press("label:Copy the command");
  await app.wait(100);
  expect(app.shows("label:Copied")).toBe(true);
  await app.waitUntil(() => app.shows("label:Copy the command"), { timeout: 4000 });
});

test("code-block: numbers every line, and wraps the long ones on demand", async () => {
  const app = await page("code-block", "light");
  for (const number of ["1", "9", "12"]) expect(app.texts()).toContain(number);
  const line = 'text:export async function POST(request: Request) {';
  const before = app.layout(line)!;
  await app.press("label:Wrap lines");
  await app.wait(200);
  expect(app.layout(line)!.x).toBeCloseTo(before.x, 0);
  for (const number of ["1", "12"]) expect(app.texts()).toContain(number);
  expect(app.texts()).not.toContain("13");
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

test("questionnaire: an answer is needed to go on, going back keeps it, and the last submits", async () => {
  const app = await page("questionnaire", "light");
  expect(app.texts()).toContain("Question 1 of 3");
  expect(app.shows("label:Previous")).toBe(false);
  expect(app.shows("label:Skip")).toBe(false);
  await app.press("label:Next");
  expect(app.texts()).toContain("Choose an answer to continue.");

  await app.press("text:Approval checkpoints");
  expect(app.texts()).not.toContain("Choose an answer to continue.");
  await app.press("label:Next");
  expect(app.texts()).toContain("Question 2 of 3");
  expect(app.shows("text:Risks")).toBe(true);
  expect(app.shows("text:Approval checkpoints")).toBe(false);

  await app.press("text:Progress");
  await app.press("text:Risks");
  await app.press("label:Previous");
  expect(app.texts()).toContain("Question 1 of 3");
  await app.press("label:Next");
  await app.press("label:Next");
  expect(app.texts()).toContain("Question 3 of 3");
  await app.press("text:Start now");
  await app.press("label:Save plan");
  expect(app.texts()).toContain("direction: approvals, signals: progress+risks, timing: now");
});

test("questionnaire: an answer of one's own takes the place of a choice, and Return goes on", async () => {
  const app = await page("questionnaire", "light");
  await app.press("text:Tool call timeline");
  await app.type("label:Another agent feature", "Voice");
  await app.submit("label:Another agent feature");
  expect(app.texts()).toContain("Question 2 of 3");
  await app.press("label:Skip");
  expect(app.texts()).toContain("Question 3 of 3");
  await app.press("text:Add it to the backlog");
  await app.press("label:Save plan");
  expect(app.texts()).toContain("direction: Voice, signals: skipped, timing: backlog");
});

test("questionnaire: the keyboard picks by letter, confirms with Return and moves with the arrows", async () => {
  const app = await page("questionnaire", "light");
  await app.press("text:Tool call timeline");
  await app.keyboard.press("c");
  await app.keyboard.press("Enter");
  await app.wait(100);
  expect(app.texts()).toContain("Question 2 of 3");
  await app.keyboard.press("a");
  await app.keyboard.press("b");
  await app.keyboard.press("a");
  await app.keyboard.press("ArrowRight");
  await app.wait(100);
  expect(app.texts()).toContain("Question 3 of 3");
  await app.keyboard.press("b");
  await app.keyboard.press("cmd+Enter");
  expect(app.texts()).toContain("direction: handoffs, signals: decisions, timing: next-cycle");
});

test("markdown: a link is reported, not opened", async () => {
  const app = await page("markdown", "light");
  expect(app.texts()).toContain("Why the install stops");
  await app.press("text:the pnpm docs");
  expect(app.texts()).toContain("https://pnpm.io/cli/install");
});

test("markdown: a reply that streams in grows to the whole of it", async () => {
  const app = await open("..", { width: 880, height: 640, storage: { page: "markdown", bare: "1" }, clock: {} });
  await app.press("label:Stream again");
  await app.clock!.runFor(100);
  expect(app.shows("text:Checks")).toBe(true);
  expect(app.shows("text:Lockfile committed")).toBe(false);
  expect(app.enabled("label:Stream again")).toBe(false);
  await app.clock!.runFor(5000);
  expect(app.enabled("label:Stream again")).toBe(true);
  expect(app.shows("text:Lockfile committed")).toBe(true);
  expect(app.texts()).toContain("31s");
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
