import { open } from "nsh/test";

export const phone = (page: string) =>
  open("../..", { colorScheme: "light", storage: { page, bare: "1" } });

export type Phone = Awaited<ReturnType<typeof phone>>;

const ROUNDING = 0.5;
const TOUCH_TARGET = 44 - ROUNDING;
const PAGE_PADDING = 16 - ROUNDING;

export async function openFrom(page: string, trigger: string, shown: string) {
  const app = await phone(page);
  const safe = safeArea(app);
  await app.press(trigger);
  await app.waitFor(shown);
  await app.wait(700);
  return { app, safe };
}

export function safeArea(app: Phone) {
  const window = app.layoutTree()[0]!.frame;
  const page = pageOf(app.layoutTree()[0]!)!.frame;
  return { top: page.y, bottom: page.y + page.height, height: window.height, width: window.width };
}

type Node = ReturnType<Phone["layoutTree"]>[number];

function pageOf(node: Node): Node | undefined {
  if (node.type === "scroll") return node.children[0];
  for (const child of node.children) {
    const page = pageOf(child);
    if (page) return page;
  }
  return undefined;
}

export const bottomOf = (app: Phone, selector: string) => {
  const { y, height } = app.layout(selector);
  return y + height;
};

export { PAGE_PADDING, TOUCH_TARGET };
