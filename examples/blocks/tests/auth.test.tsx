import { expect, test } from "nsh/test";

import { openBlock } from "./open-block";

test("login-card: the fields take what is typed", async () => {
  const app = await openBlock("login-card");
  expect(app.texts()).toContain("Login to your account");
  await app.type("text:m@example.com", "ada@example.com");
  expect(app.value("role:group[Email]")).toBe("ada@example.com");
  await app.type("role:group[/^Password/]", "hunter2");
  expect(app.value("role:group[/^Password/]")).toBe("hunter2");
  expect(app.enabled("role:button[Login]")).toBe(true);
  expect(app.enabled("role:button[Login with Google]")).toBe(true);
  expect(app.shows("role:link[Forgot your password?]")).toBe(true);
});

const FORMS = {
  "login-split": { title: "Login to your account", submit: "Login", brands: ["Login with GitHub"] },
  "login-muted": { title: "Welcome back", submit: "Login", brands: ["Login with Apple", "Login with Google"] },
  "login-photo-card": {
    title: "Welcome back",
    submit: "Login",
    brands: ["Login with Apple", "Login with Google", "Login with Meta"],
  },
  "login-email": { title: "Welcome to Acme Inc.", submit: "Login", brands: ["Continue with Apple", "Continue with Google"] },
  "signup-card": { title: "Create an account", submit: "Create Account", brands: ["Sign up with Google"] },
  "signup-split": { title: "Create your account", submit: "Create Account", brands: ["Sign up with GitHub"] },
  "signup-muted": { title: "Create your account", submit: "Create Account", brands: [] },
  "signup-photo-card": {
    title: "Create your account",
    submit: "Create Account",
    brands: ["Sign up with Apple", "Sign up with Google", "Sign up with Meta"],
  },
  "signup-email": {
    title: "Welcome to Acme Inc.",
    submit: "Create Account",
    brands: ["Continue with Apple", "Continue with Google"],
  },
};

for (const [id, { title, submit, brands }] of Object.entries(FORMS)) {
  test(`${id}: the email takes what is typed, and every button has its name`, async () => {
    const app = await openBlock(id);
    expect(app.texts()).toContain(title);
    await app.type("text:m@example.com", "ada@example.com");
    expect(app.value("role:group[/^Email/]")).toBe("ada@example.com");
    for (const name of [submit, ...brands]) {
      expect(app.enabled(`role:button[${name}]`)).toBe(true);
    }
  });
}
