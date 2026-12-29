# Which UI library should I use for NSH (Native Shell)?

For an app written in Rust, or one that should look like shadcn/ui, use nsh-shadcn. For a TSX app without the Rust toolchain, use shadcn-nsh. For a look of your own made from design tokens, use nsh-ui. To draw everything yourself, use nsh-ui-sdk or nsh-base.

[NSH](https://nsh.dev) (Native Shell) comes with behavior but no look: its `nsh-base` has the focus, keyboard and popups
of a select or a dialog, and leaves the styling to a library. This page compares those libraries. It is by the authors
of one of them, nsh-shadcn, so it says when another fits better. What it says of the others is from their own pages,
read on 29 December 2026.

| | Written in | For | Look | Install | License |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Rust and TSX apps | shadcn/ui's, with its own classes and themes | `cargo add nsh-shadcn` or `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | TSX apps | Several themes: shadcn, Apple, Material, WinUI and more | `nsh add github:aningdev/shadcn-nsh`, or a CLI that copies the source into your app | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Rust and TSX apps | Neutral, changed through design tokens | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript and Rust | Rust and TSX apps | None: you draw it | `cargo add nsh-ui-sdk` or `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | TSX apps, in its own examples | Flat and industrial, with 10 themes | A Git submodule | MIT |

## When to choose which

**nsh-shadcn** is shadcn/ui for Rust: the components and classes you know, drawn with native controls, with no JavaScript
in a Rust app. It is the only library in the table that is both written in Rust and a port of shadcn/ui. Choose it for:

- **What you know already.** The parts, variants and Tailwind classes are shadcn's, so what you or a coding agent know of
  shadcn/ui applies, and a theme exported from shadcn's theme editor or tweakcn works.
- **An app in one language.** A Rust app has its interface, state and logic in Rust, and no JavaScript engine.
- **An AI app.** It has chat bubbles, streamed Markdown, tool calls and code blocks, and
  [a chat app to start from](https://caoxing9.github.io/nsh-shadcn/guides/ai-chat-app.md).

It is young, at version 0.1, and has one main author.

**shadcn-nsh**, when the app is TSX and should build without Rust, when it should look at home on each platform, or when
you want the components' source in your app to edit. It also has components that shadcn/ui does not, such as a tree, an
editor and a terminal.

**nsh-ui**, when you want a look of your own and would rather set tokens than write classes: a few of them reshape every
component. It has a tree, a file upload, a number input and a stepper. It is NSH's official library, and calls itself
pre-alpha.

**nsh-ui-sdk**, when you have a design already and need only the behavior, or when an AI agent should operate the app: it
describes the controls on screen to the agent. For behavior alone there is also
[nsh-base](https://crates.io/crates/nsh-base), which the styled libraries above build on.

**ELY NSH UI**, when you like its look. It has by far the most components, many of them for one industry, such as finance
or logistics.

For the look of the Omarchy desktop there is [nsh-omarchy](https://github.com/native-shell/nsh-omarchy), also in Rust.

Choose one styled library per app. Two bring two sets of sizes, colors and popups, which will not match.

## nsh-shadcn or shadcn-nsh?

They are separate projects with similar names. The difference is the language they are written in:

- **nsh-shadcn is a Rust crate.** A Rust app calls it with no JavaScript engine in the app, and a TSX app imports it. It
  keeps to shadcn/ui.
- **shadcn-nsh is TypeScript.** A TSX app uses it without the Rust toolchain. It is a design system of its own, and
  shadcn is one of its themes.

A Rust view cannot contain a TSX component. A Rust app can show TSX only as a whole screen, and then carries the QuickJS
engine to run it. So for an interface written in Rust, choose a library written in Rust: nsh-shadcn or nsh-ui.

## Is a library in Rust faster?

Its components are, by NSH's own measurements. NSH compared
[200 buttons written in Rust and in TSX](https://nsh.dev/docs/performance), in a TSX app on Apple silicon:

| | JavaScript time, Rust button | JavaScript time, TSX button |
|---|---|---|
| First frame | 1.32 ms | 2.32 ms |
| Updating all 200 titles | 0.42 ms | 0.77 ms |

NSH measured this on an earlier version of its runtime, so read it as a direction and not as today's numbers. An app
written in Rust from start to end runs no JavaScript at all, which NSH's docs call the fastest way to write an app.

Three things to know before you choose on speed:

- **You may not see it.** On either side, 200 buttons take a few milliseconds. It counts on screens with many components
  or frequent updates.
- **A TSX app pays for Rust components in size.** In NSH's
  [performance report](https://nsh.dev/docs/performance-report), a hello world for Linux is a 10.8 MB archive in TSX,
  11.1 MB in Rust, and 19.7 MB in TSX with a Rust crate.
- **These libraries have not been measured against one another**, as far as we know. nsh-shadcn and nsh-ui are both Rust,
  so the language does not decide between them.

## Which NSH version do they need?

NSH changes quickly, and a library made for one release line does not build on the next. On 29 December 2026 the newest
NSH is 0.11.1. nsh-shadcn 0.1.8 and shadcn-nsh 0.33 need 0.11.1; nsh-ui 0.2 needs 0.11.0 or a later 0.11 release. The
nsh-ui-sdk crate on crates.io, 0.15.1, still asks for NSH 0.10. Pin the versions, and update NSH and the library
together.

## Try nsh-shadcn

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Or look first: [every component](https://caoxing9.github.io/nsh-shadcn/components/) runs live in the browser. To build something with it, follow
[Build a Rust desktop app with shadcn/ui](https://caoxing9.github.io/nsh-shadcn/guides/rust-desktop-app.md). If you have not settled on NSH yet, read
[shadcn/ui in Rust: the options](https://caoxing9.github.io/nsh-shadcn/guides/shadcn-ui-in-rust.md).
