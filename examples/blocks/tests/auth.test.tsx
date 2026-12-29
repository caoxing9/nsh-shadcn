import { expect, test } from "nsh/test";

import { openBlock } from "./open-block";

test("login-01: the fields take what is typed", async () => {
  const app = await openBlock("login-01");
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
  "login-02": { title: "Login to your account", submit: "Login", brands: ["Login with GitHub"] },
  "login-03": { title: "Welcome back", submit: "Login", brands: ["Login with Apple", "Login with Google"] },
  "login-04": {
    title: "Welcome back",
    submit: "Login",
    brands: ["Login with Apple", "Login with Google", "Login with Meta"],
  },
  "login-05": { title: "Welcome to Acme Inc.", submit: "Login", brands: ["Continue with Apple", "Continue with Google"] },
  "signup-01": { title: "Create an account", submit: "Create Account", brands: ["Sign up with Google"] },
  "signup-02": { title: "Create your account", submit: "Create Account", brands: ["Sign up with GitHub"] },
  "signup-03": { title: "Create your account", submit: "Create Account", brands: [] },
  "signup-04": {
    title: "Create your account",
    submit: "Create Account",
    brands: ["Sign up with Apple", "Sign up with Google", "Sign up with Meta"],
  },
  "signup-05": {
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
