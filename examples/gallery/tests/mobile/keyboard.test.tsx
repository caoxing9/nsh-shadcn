import { expect, test } from "nsh/test";
import { openFrom } from "./phone";

for (const { page, trigger, closes } of [
  { page: "dialog", trigger: "Open Dialog", closes: "Cancel" },
  { page: "sheet", trigger: "bottom", closes: "Save changes" },
]) {
  test(`the ${page}'s button takes a tap while the keyboard is up`, async () => {
    const { app } = await openFrom(page, trigger, "Edit profile");
    await app.type("label:Username", "x");
    await app.wait(700);
    expect(app.value("label:Username")).toBe("@peduartex");
    await app.press(closes);
    await app.waitFor("Edit profile", { state: "gone" });
  });
}
