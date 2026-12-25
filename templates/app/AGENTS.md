# Working on this app

A Rust app on [NSH](https://nsh.dev) (native views, no web view) with
[nsh-shadcn](https://caoxing9.github.io/nsh-shadcn/) for its UI.

- Use nsh-shadcn's components (`use nsh_shadcn as ui`) before writing a control. A component's
  constructors, props and examples: `https://caoxing9.github.io/nsh-shadcn/components/<id>.md` (index:
  <https://caoxing9.github.io/nsh-shadcn/llms.txt>), or the crate's source in
  `~/.cargo/registry/src/*/nsh-shadcn-*/src/ui/`. Look a prop up, do not guess it.
- Style with Tailwind classes: `.app_class("flex-row gap-2")`. Colors are the theme's tokens (`bg-background`,
  `text-muted-foreground`), never fixed ones, so dark mode and themes work.
- A component's function runs once. What changes is a `signal`, read inside a closure:
  `text(move || count.get().to_string())`. Use `when` for a branch and `each` for a list.
- A page is a file in `src/pages/`, a variant of `Page` in `src/lib.rs` and its line in each `match`. State that must
  outlive a page is made in `App`.
- Hundreds of rows or more: NSH's virtualized `list`, not `each`.

Check with `cargo clippy` and `nsh test`; add a test to `tests/app.test.tsx` for what a user can do.
