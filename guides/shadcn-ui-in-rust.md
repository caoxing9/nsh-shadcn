# shadcn/ui in Rust: the options

How to give a Rust app shadcn/ui's look: nsh-shadcn, GPUI Kit, Dioxus components, or the original in Tauri. What each draws with, where it runs, and when to choose it.

shadcn/ui is React components for the browser. A Rust app that should look like it has four main routes. This page is
by the authors of one of them, nsh-shadcn, so it says when another fits better. What it says of the others is from
their own pages, read in December 2026.

| | Draws with | Runs on | You write | shadcn/ui |
|---|---|---|---|---|
| **nsh-shadcn** on [NSH](https://github.com/longbridge/nsh) | Native views: AppKit, UIKit, Android, Win32, GTK 4; HTML on the web | macOS, Windows, Linux, iOS, Android, web | Rust or TSX | A port: shadcn's own classes, parts, props and themes |
| [GPUI Kit](https://github.com/longbridge/gpui-component) (gpui-component) | GPUI, on the GPU | macOS, Windows, Linux, WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | A web view; WGPU or Freya experimentally | Web, macOS, Windows, Linux, iOS, Android | Rust (`rsx!`) | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) with shadcn/ui itself | The system's web view | Windows, macOS, Linux, iOS, Android | TypeScript for the UI, Rust behind it | The original |

## When to choose which

**nsh-shadcn**, when the app should have native views and shadcn's look, on the desktop and on phones, or when the team
(or its coding agent) knows shadcn/ui: the class strings and the parts are the same. It is young, at version 0.1, and so
is NSH: expect changes between versions.

**GPUI Kit**, for a desktop app that draws a lot, such as an editor or a trading screen. GPUI draws every pixel itself,
so the app looks the same everywhere and does not use the platform's controls.

**Dioxus**, when the app is mostly a website, or when you want React's model in Rust with HTML and CSS underneath.

**Tauri**, when you have a React app with shadcn/ui already, or need a web library that has no Rust counterpart. You get
the real shadcn/ui, and a web view with it.

## Without shadcn's look

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced) and [Slint](https://github.com/slint-ui/slint)
are established Rust GUI libraries with looks of their own. Choose one of them if shadcn/ui is not a requirement: egui
for tools and debug panels, iced for an app in Elm's style, Slint for a UI in its own markup language, on embedded
devices too.

For Leptos and Yew there was a [port of shadcn/ui](https://github.com/RustForWeb/shadcn-ui); its repository was archived
in February 2026.

## How close is nsh-shadcn?

Each component is drawn next to shadcn's own markup in a browser, in light and dark, and compared. Where NSH cannot do
what CSS does, the component's page lists the difference under "Where NSH differs". What is not there: `form`, which
is a wrapper around react-hook-form.

## Try it

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Or look first: [every component](https://caoxing9.github.io/nsh-shadcn/components/) runs live in the browser. To build something with it, follow
[Build a Rust desktop app with shadcn/ui](https://caoxing9.github.io/nsh-shadcn/guides/rust-desktop-app.md).
