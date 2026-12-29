# nsh-shadcn blocks

shadcn/ui's [blocks](https://ui.shadcn.com/blocks), full-window templates, built with nsh-shadcn's components and the
blocks' own class strings: what an app made with nsh-shadcn looks like. One block at a time fills a 1280 × 800 window.

| Block | What it is |
|---|---|
| `dashboard-01` | A dashboard: an inset sidebar, metric cards, an area chart by date range, and a table whose rows are selected, paged, reordered by dragging and opened in a drawer (Sidebar, Card, Chart, Data Table, Tabs, Drawer). |
| `login-01` … `login-05` | Login forms: in a card, beside a cover image, on a muted page, with an image in one card, email only (Card, Field, Input, Button). |
| `signup-01` … `signup-05` | The same five as sign-up forms. |
| `sidebar-07` | An app shell: a sidebar that collapses to icons (team switcher, collapsible navigation, projects with actions, user menu, rail) beside a header with a breadcrumb (Sidebar, Collapsible, Dropdown Menu, Avatar, Breadcrumb, Separator). |
| `sidebar-11` | A collapsible file tree and the changed files. |
| `sidebar-12` | A calendar and groups of calendars. |
| `sidebar-13` | A settings dialog with a sidebar. |
| `sidebar-14` | A sidebar on the right with a table of contents. |

Not ported: `sidebar-01` to `sidebar-06`, `sidebar-08` to `sidebar-10`, `sidebar-15` and `sidebar-16`.

```sh
nsh run                               # the first block; mod+] / mod+[ switch blocks, mod+j light / dark
nsh test --target macos --headless    # behavior, and screenshots to ../../screenshots/blocks/
```

Each block is a file in `src/blocks/` (`dashboard-01` a directory); `auth.rs`, `nav_user.rs` and `shell.rs` hold what
several blocks share. `tools/reference/blocks/<id>.html` is the same block in shadcn's own markup
(`python3 tools/reference.py blocks/<id>` at the repository's root); render it in a browser at 1280 × 800, device
scale 2, as `reference/blocks/<id>-{light,dark}.png` (`#dark` for dark), and open
`reference/compare.html?c=blocks/<id>`.

A new block is also described in `tools/blocks.json`, which the docs site's Blocks page shows.

## Where they differ from shadcn's

- `dashboard-01`: rows are reordered by dragging, not by keyboard. "Select all" has no indeterminate look. The chart's
  curve and the place of its axis labels are NSH's, a few points from Recharts'. In the drawer, a type or status that
  the selects do not list shows their placeholder, where shadcn's shows nothing.
- `sidebar-12`: the calendar opens on October 2024, as shadcn's picture of it does, without marking a day as today.
- `sidebar-13`: the first item shows the focus ring when the dialog opens.
