# nsh-shadcn blocks

shadcn/ui's [blocks](https://ui.shadcn.com/blocks), full-window templates, built with nsh-shadcn's components and the
blocks' own class strings: what an app made with nsh-shadcn looks like. One block at a time fills a 1280 × 800 window.

| Block | What it is |
|---|---|
| `login-01` | A login form in a card (Card, Field, Input, Button). |
| `sidebar-07` | An app shell: a sidebar that collapses to icons (team switcher, collapsible navigation, projects with actions, user menu, rail) beside a header with a breadcrumb (Sidebar, Collapsible, Dropdown Menu, Avatar, Breadcrumb, Separator). |

```sh
nsh run                                       # the first block; mod+] / mod+[ switch blocks, mod+j light / dark
nsh test --target macos tests/blocks.test.tsx # behavior, and screenshots to ../../screenshots/blocks/
```

Each block is a file in `src/blocks/` whose doc lists where it differs from shadcn's. `tools/reference/blocks/<id>.html`
is the same block in shadcn's own markup (`python3 tools/reference.py blocks/<id>` at the repository's root); render it
in a browser at 1280 × 800, device scale 2, as `reference/blocks/<id>-{light,dark}.png` (`#dark` for dark), and open
`reference/compare.html?c=blocks/<id>`.
