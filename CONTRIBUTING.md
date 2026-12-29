# Contributing

[AGENTS.md](AGENTS.md) says how a component is ported and verified, [DESIGN.md](DESIGN.md) why. Every change goes
through a pull request; CI runs on each.

## CI

`.github/workflows/ci.yml`, on pull requests and `main`:

- **No comments** (Linux): `python3 -I tools/no_comments.py` and [oxlint](https://oxc.rs) with `.oxlintrc.json` (the
  rule `tools/oxlint/no-comments.js`, and file names in kebab-case or PascalCase). Neither needs an install in the
  repository; `--fix` on either removes the comments (oxlint takes a run per line of a block).
- **Library** (macOS, Linux, Windows): `cargo test --lib` (every class string known to NSH's parser, every unit test)
  and `cargo clippy --all-targets -- -D warnings`, on a pinned Rust (`RUST_VERSION`); and
  `python3 -I tools/version.py`, which fails when the crate's version differs between `Cargo.toml`, the three
  `Cargo.lock` files and `examples/tsx/nsh.lock`.
- **Gallery UI tests** (macOS, Linux, Windows): builds `examples/gallery`, installs the NSH CLI (`NSH_VERSION`, with
  NSH's own installer) and runs every `examples/gallery/tests/*.test.tsx` in real windows
  (`nsh test --target <platform>`; on Linux on Xvfb). Each platform's screenshots and JUnit reports are uploaded as
  the `gallery-<platform>` artifact.
- **Starter app and TSX examples** (Linux): type-checks and runs `examples/tsx`, whose `components/` the docs show; and
  makes an app from `templates/app` and one from `templates/chat` with `tools/new.sh`, as a user does, and runs its lints
  and UI tests. The first builds with the nsh-shadcn on crates.io, not this repository's: it may only use what is
  published. The chat app builds with this repository's, and works for users once that is published. When a release moves to a new NSH, set the template's `nsh-*` and `nsh-shadcn` versions once it is on
  crates.io.

**Docs site** (`.github/workflows/site.yml`): on every push to `main`, `tools/site.sh` builds the site and the result
is committed to the `gh-pages` branch, so the site shows main's components and `Cargo.toml`'s version without a manual
step; it then tells the IndexNow engines. On a pull request that touches `tools/` or the workflow it only builds.

`tools/site.sh` needs the NSH CLI, [uv](https://docs.astral.sh/uv/) (for Pillow) and an LLVM with wasm32 support on
`PATH` for the C dependencies (macOS: `brew install llvm`, then `PATH="$(brew --prefix llvm)/bin:$PATH"`).

The workflows pin `RUST_VERSION`, so that a new Rust's lints break nothing on their own, and `NSH_VERSION`, the version
of the `nsh-*` crates in `Cargo.toml`: keep both the same in `ci.yml` and `site.yml`. `NSH_SHADCN_TEMPLATE` makes
`tools/new.sh` use a local template directory in place of GitHub's.

Two scheduled workflows open issues instead of changing code:

- **Upstream drift** (weekly, `.github/workflows/upstream-drift.yml`): `python3 -I tools/upstream.py` compares each
  ported shadcn source, at the commit `tools/upstream.json` records for it, with the same file upstream now, and lists
  the strings that changed. It watches two directories: `new-york-v4`, and `bases/radix`, where shadcn adds the
  components new-york-v4 does not get; the look of those is in a stylesheet per style, of which the port follows Vega's
  (`style-vega.css`), compared too. A component new in either is reported. After porting a component's change, record it:
  `python3 -I tools/upstream.py --accept <name>`. A newly ported component gets its line in `tools/upstream.json`, and
  its module doc names its shadcn file ("after shadcn/ui's `<name>.tsx`"): the check fails when the two disagree.
- **NSH release watch** (daily, `.github/workflows/nsh-release.yml`): `python3 -I tools/nsh_release.py` opens an issue
  once per stable NSH release newer than `Cargo.toml`'s (nightlies and pre-releases are ignored).

## Releasing

Every release is a 0.1.x patch bump. `python3 tools/version.py 0.1.x` sets the version in `Cargo.toml`, the lock
files and the TSX example's `nsh.lock` in one go (CI fails a pull request where they differ). Merge that pull request:
the docs site then rebuilds itself from `main` (`.github/workflows/site.yml`). Last, tag `v0.1.x`, publish the crate and
create the GitHub release.

## Screenshots

`screenshots/` holds the macOS screenshots the gallery's tests take (`nsh test --target macos`), compared with
`reference/` (AGENTS.md, "Verify").

`app.screenshot` on macOS asks the window server for the window as it composited it (Core Animation filters such as
`dark:brightness-[0.2]`, the window's rounded corners). When the window server's picture is blank, NSH draws the window
in process instead, which loses those, and the test output says so:

```
warn screenshot drawn in process, which differs from the screen: the window server's picture is blank
```

That happens when the **display is asleep** while the tests run: it is not a permission (an
app's own windows need no Screen Recording permission). Keep the display awake for the run and check the output for
that line before committing screenshots:

```sh
cd examples/gallery
caffeinate -d nsh test --target macos tests/basics.test.tsx
```

`nsh test --target macos` opens its windows on the first display besides the primary one (`--display <N>` picks
another): that display must be awake too.

CI's macOS screenshots (the `gallery-macos` artifact) are the window server's too, filters and corners included, but
at 1x: the runner's display is not Retina, while `screenshots/` and `reference/` are at device scale 2. Use them to see
what a pull request changes; the committed screenshots stay a Retina Mac's.
