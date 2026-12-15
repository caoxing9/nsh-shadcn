// Typography (shadcn's `typography-*.tsx` classes on the page's own
// elements, on the basics family's page): every example shows, and
// screenshots in light and dark, drawn by macOS (`nsh test --target macos`),
// to compare with shadcn/ui's own (`reference/typography-{light,dark}.png`,
// `reference/compare.html?c=typography`). Paths are relative to
// examples/gallery.
import { expect, open, test } from "nsh/test";

const page = (colorScheme: "light" | "dark") =>
  open("..", { width: 880, height: 640, colorScheme, storage: { page: "typography", bare: "1" } });

test("typography: every example shows, inside the content area", async () => {
  const app = await page("light");
  for (const text of [
    "Taxing Laughter: The Joke Tax Chronicles",
    "The People of the Kingdom",
    "The Joke Tax",
    "People stopped telling jokes",
    "King's Treasury",
    "Ecstatic",
    "1st level of puns: 5 gold coins",
    "@radix-ui/react-alert-dialog",
    "Are you absolutely sure?",
    "Email address",
    "Enter your email address.",
  ]) {
    expect(app.texts()).toContain(text);
  }
  for (const last of ["text:3rd level of one-liners : 20 gold coins", "text:Enter your email address."]) {
    const l = app.layout(last)!;
    expect(l.y + l.height).toBeLessThan(640);
  }
});

for (const scheme of ["light", "dark"] as const) {
  test(`typography: screenshot (${scheme})`, async () => {
    const app = await page(scheme);
    await app.screenshot(`../../screenshots/typography-${scheme}.png`);
  });
}
