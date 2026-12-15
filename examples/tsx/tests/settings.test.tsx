// The settings screen, driven through its UI: the tabs, the form, the
// select, the switches, the dialog, the menu, the toasts and the light /
// dark switch; then screenshots in light and dark (`nsh test --target macos`
// draws them in a real macOS window; paths are relative to examples/tsx,
// where `nsh test` runs).
import { expect, open, test } from "nsh/test";

const app = (colorScheme: "light" | "dark" = "light") =>
  open("../App.tsx", { width: 900, height: 760, colorScheme });

test("save shows a success toast with the form's values", async () => {
  const ui = await app();
  await ui.clear("label:Name");
  await ui.type("label:Name", "Grace Hopper");
  await ui.press("Save changes");
  await ui.waitFor("Settings saved");
  await ui.waitFor("Grace Hopper · ada@example.com");
});

test("an invalid email shows the field's error and an error toast", async () => {
  const ui = await app();
  expect(ui.texts()).not.toContain("Enter a valid email address.");
  await ui.clear("label:Email");
  await ui.type("label:Email", "ada");
  await ui.waitFor("Enter a valid email address.");
  await ui.press("Save changes");
  await ui.waitFor("Check the highlighted fields");
  await ui.type("label:Email", "@example.com");
  await ui.waitFor("Enter a valid email address.", { state: "gone" });
});

test("the select chooses a language", async () => {
  const ui = await app();
  expect(ui.texts()).toContain("English");
  await ui.press("label:Language");
  await ui.waitFor("Deutsch");
  await ui.press("Deutsch");
  // The list closes and the trigger shows the choice.
  await ui.waitFor("English", { state: "gone" });
  expect(ui.texts()).toContain("Deutsch");
});

test("the tabs switch panels; a switch toggles", async () => {
  const ui = await app();
  await ui.press("Notifications");
  await ui.waitFor("Choose what we email you about.");
  expect(ui.texts()).not.toContain("Save changes");
  expect(ui.accessibility("label:Marketing")?.checked).toBe("false");
  await ui.press("label:Marketing");
  await ui.waitUntil(() => ui.accessibility("label:Marketing")?.checked === "true");
  await ui.press("Account");
  await ui.waitFor("Save changes");
});

test("the dialog invites a teammate, Cancel closes it", async () => {
  const ui = await app();
  await ui.press("Team");
  await ui.press("Invite teammate");
  await ui.waitFor("Invite a teammate");
  await ui.press("Cancel");
  await ui.waitFor("Invite a teammate", { state: "gone" });

  await ui.press("Invite teammate");
  await ui.waitFor("Invite a teammate");
  await ui.type("label:Teammate's email", "grace@example.com");
  await ui.press("Send invite");
  await ui.waitFor("Invite a teammate", { state: "gone" });
  await ui.waitFor("Invitation sent");
  await ui.waitFor("We emailed grace@example.com.");
  await ui.press("Undo");
  await ui.waitFor("Invitation withdrawn");
});

test("the account menu opens; Log out shows a toast", async () => {
  const ui = await app();
  await ui.press("Ada Lovelace");
  await ui.waitFor("My Account");
  await ui.press("Log out");
  await ui.waitFor("My Account", { state: "gone" });
  await ui.waitFor("Signed out");
});

test("the header switches between light and dark", async () => {
  const ui = await app();
  await ui.press("Dark mode");
  await ui.waitFor("Light mode");
  await ui.press("Light mode");
  await ui.waitFor("Dark mode");
});

for (const scheme of ["light", "dark"] as const) {
  test(`screenshot (${scheme})`, async () => {
    const ui = await app(scheme);
    await ui.press("Save changes");
    await ui.waitFor("Settings saved");
    // The toast's entrance is over.
    await ui.wait(700);
    await ui.screenshot(`screenshots/settings-${scheme}.png`);
  });
}
