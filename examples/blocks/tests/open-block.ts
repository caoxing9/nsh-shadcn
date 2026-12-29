import { open } from "nsh/test";

export type Scheme = "light" | "dark";

export const openBlock = (id: string, colorScheme: Scheme = "light") =>
  open("..", { width: 1280, height: 800, colorScheme, storage: { block: id } });

export const screenshotPath = (name: string, scheme: Scheme) => `../../screenshots/blocks/${name}-${scheme}.png`;
