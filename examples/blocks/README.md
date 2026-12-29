# nsh-shadcn blocks

shadcn/ui's [blocks](https://ui.shadcn.com/blocks), full-window templates, built with nsh-shadcn's components and the
blocks' own class strings: what an app made with nsh-shadcn looks like. One block at a time fills a 1280 × 800 window.

| Block | shadcn's | What it is |
|---|---|---|
| `dashboard` | `dashboard-01` | A dashboard: an inset sidebar, metric cards, an area chart by date range, and a table whose rows are selected, paged, reordered by dragging and opened in a drawer (Sidebar, Card, Chart, Data Table, Tabs, Drawer). |
| `login-card` | `login-01` | A login form in a card (Card, Field, Input, Button). |
| `login-split` | `login-02` | A login form beside a cover photo. |
| `login-muted` | `login-03` | A login form in a card on a muted page. |
| `login-photo-card` | `login-04` | A login form and a photo in one card. |
| `login-email` | `login-05` | An email-only login. |
| `sidebar-collapsible` | `sidebar-07` | An app shell: a sidebar that collapses to icons (team switcher, collapsible navigation, projects with actions, user menu, rail) beside a header with a breadcrumb (Sidebar, Collapsible, Dropdown Menu, Avatar, Breadcrumb, Separator). |
| `sidebar-file-tree` | `sidebar-11` | A collapsible file tree and the changed files. |
| `sidebar-calendar` | `sidebar-12` | A calendar and groups of calendars. |
| `sidebar-right` | `sidebar-14` | A sidebar on the right with a table of contents. |
| `settings-dialog` | `sidebar-13` | A settings dialog with a sidebar. |
| `signup-card` … `signup-email` | `signup-01` … `signup-05` | The five logins as sign-up forms, under the same names. |

Not ported: `sidebar-01` to `sidebar-06`, `sidebar-08` to `sidebar-10`, `sidebar-15` and `sidebar-16`.

## Copy one into an app

The [Blocks page](https://caoxing9.github.io/nsh-shadcn/blocks/) shows each block live, with its code as one Rust file:

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/blocks/login-card.rs -o src/login_card.rs
cargo add nsh-shadcn nsh-base
```

Then `mod login_card;` and `view().flex_1().child(login_card::page())`. `python3 tools/blocks.py login-card`, at the
repository's root, prints the same file.

## Work on them

```sh
nsh run                               # the first block; mod+] / mod+[ switch blocks, mod+j light / dark
nsh test --target macos --headless    # behavior, and screenshots to ../../screenshots/blocks/
```

Each block is a file in `src/blocks/` (`dashboard` a directory); `auth.rs`, `nav_user.rs` and `shell.rs` hold what
several blocks share. `tools/reference/blocks/<id>.html` is the same block in shadcn's own markup
(`python3 tools/reference.py blocks/<id>` at the repository's root); render it in a browser at 1280 × 800, device
scale 2, as `reference/blocks/<id>-{light,dark}.png` (`#dark` for dark), and open
`reference/compare.html?c=blocks/<id>`.

A block's name says what it is, not a number. A new one is also described in `tools/blocks.json` (its title, and the
shadcn block it is), in the order of `src/blocks/mod.rs`. `tools/blocks.py` makes the one file of each: the block, the
shared helpers it uses, and its SVGs. `python3 tools/blocks.py --check` compiles every one on its own;
`tools/site.sh` runs it before it builds the site.

## Where they differ from shadcn's

- `dashboard`: rows are reordered by dragging, not by keyboard. "Select all" has no indeterminate look. The chart's
  curve and the place of its axis labels are NSH's, a few points from Recharts'. In the drawer, a type or status that
  the selects do not list shows their placeholder, where shadcn's shows nothing.
- `sidebar-calendar`: the calendar opens on October 2024, as shadcn's picture of it does, without marking a day as today.
- `settings-dialog`: the first item shows the focus ring when the dialog opens.
