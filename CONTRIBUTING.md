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
  makes an app from `templates/app` with `tools/new.sh`, as a user does, and runs its lints
  and UI tests. It builds with the nsh-shadcn on crates.io, not this repository's: the template may only use what is
  published. When a release moves to a new NSH, set the template's `nsh-*` and `nsh-shadcn` versions once it is on
  crates.io. Until then its UI tests run with the NSH CLI of the NSH it resolves to, as a CLI refuses another NSH's
  crates.

**Docs site** (`.github/workflows/site.yml`): on every push to `main`, `tools/site.sh` builds the site and the result
is committed to the `gh-pages` branch, so the site shows main's components and `Cargo.toml`'s version without a manual
step; it then tells the IndexNow engines. On a pull request that touches `tools/` or the workflow it only builds.
`tools/site.sh` first compiles the one file the site copies of each block (`tools/blocks.py --check`).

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

## Checks to run by hand

CI does not run these yet.

- **Roles and names**: `cargo test --test accessibility` in `examples/gallery` opens every page, and what 16 triggers open,
  in NSH's headless engine: whatever takes a press has a role and a name, every input a name or a placeholder. A new
  page is in it by itself; add its trigger to `OPENED` when it opens something.
- **Touch in every style**: `cargo test --test phone` in `examples/gallery` plays an iPhone in the headless engine: rows of
  menus and lists are 44 points tall, and a control's touch area reaches 8 points around it and not past the next one,
  in New York and the eight styles.
- **Phones**: `examples/gallery/tests/mobile/` checks safe areas, rows and controls a finger can hit, buttons above the
  keyboard and the drawer's swipe, on a simulator or an emulator of NSH's own that shows no window
  (`nsh component add ios` or `android` once):

  ```sh
  cd examples/gallery && nsh test --target ios --headless tests/mobile/*.test.tsx   # or --target android
  ```
- **What a change does to the screenshots**: `tools/visual.py` compares two directories of them, taken by the same kind of
  machine, and writes the old, the new and the difference side by side. It fails when more than 60 pixels of a page
  differ by more than 8 of 255; three CI runs of the same code stayed under 20. `--expected FILE` lists the pages a
  change means to alter. Pages that move (spinner, skeleton, trace, badge; on Linux also empty) are listed, never failed:

  ```sh
  uv run --no-project --with pillow python -I tools/visual.py BEFORE AFTER --platform macos --out visual
  ```

  `tools/visual.sh` does it in a CI run, against the screenshots of `main`'s last green run. A display's color profile
  shifts saturated colors, so compare runs on one display.

## Benchmark

```sh
cd examples/gallery && cargo bench --bench opening
```

opens every gallery page and tables of 100 to 10,000 rows 15 times each in NSH's headless engine, and prints the median time
until the last view is mounted. It measures the components' own work: building views, resolving classes, layout. Text is
measured approximately and nothing is drawn, so a window adds to it.

On 2026-12-29, on an Apple M5 Pro (64 GB, macOS 27.0, Rust 1.99.1, NSH 0.11.1):

| | Median | Views |
|---|---:|---:|
| Data Table, the slowest page | 6.9 ms | 407 |
| Calendar | 1.6 ms | 398 |
| Styles | 0.8 ms | 133 |
| Every other page | 0.6 ms or less | 138 or less |
| `table_body`, 100 rows of 4 cells | 2.8 ms | 914 |
| `table_body`, 1,000 rows | 41.3 ms | 9,014 |
| `table_body`, 10,000 rows | 458 ms | 90,014 |
| `list` in its place, 100 to 10,000 rows | 1.4 ms | 472 |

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
