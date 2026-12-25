# My App

A native app in Rust, with [shadcn/ui's components](https://caoxing9.github.io/nsh-shadcn/) on
[NSH](https://nsh.dev). Made from nsh-shadcn's starter.

```sh
nsh run                    # a window on this machine, rebuilt as you edit
nsh run --target ios       # or android, web, linux, windows, macos
nsh test                   # tests/app.test.tsx, headless
nsh package --target macos # an app to give to others
```

`cargo run` opens it too, on this machine's desktop.

| Where | What |
|---|---|
| `src/lib.rs` | The window, the sidebar and the pages it shows |
| `src/pages/` | A file per page |
| `src/settings.rs` | Light and dark, the theme's color, saved across launches |
| `nsh.json` | The app's name, id, version |
| `tests/` | UI tests |

Components, each running live with its Rust: <https://caoxing9.github.io/nsh-shadcn/>. For more icons than the built-in
ones, `cargo add nsh-icon-lucide`. A coding agent gets the components' skill with `npx skills add caoxing9/nsh-shadcn`.

Keep the `nsh-*` crates in `Cargo.toml` at the version of `nsh --version`.
