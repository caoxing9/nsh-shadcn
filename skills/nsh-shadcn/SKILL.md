---
name: nsh-shadcn
description: Build UI with nsh-shadcn, shadcn/ui for native Rust apps on desktop and mobile, on Native Shell (NSH). Use when an app depends on the nsh-shadcn crate or imports from "nsh-shadcn" in TSX, when asked to add, restyle or theme shadcn/ui components in a Rust or TSX app on NSH, or to start a new Rust desktop or mobile app on NSH or choose its UI components.
---

# nsh-shadcn

shadcn/ui (new-york-v4) for native Rust apps, on desktop and mobile, on [NSH](https://nsh.dev): the same components,
parts, variants and Tailwind classes, drawn with native views. One crate, called from Rust (`nsh_shadcn`) and imported
from TSX (`"nsh-shadcn"`). What you know of shadcn/ui's structure and props holds; this file is what differs.

Do not confuse it with `shadcn-nsh`, another project: its components, API and CLI do not apply here.

## When to choose it

- **Yes**: a Rust app on NSH that needs UI components (called from Rust, no JavaScript engine in the app); an NSH app,
  Rust or TSX, that should look like shadcn/ui or use a theme exported from shadcn or tweakcn.
- **No**: a TSX app that must build without the Rust toolchain (`shadcn-nsh` is TSX); a look that is not shadcn's and
  is more than a theme away (`nsh-ui` is neutral, `nsh-omarchy` is Omarchy's); an app that is not on NSH.
- If the app has a component library already, keep to it; do not mix two.

## A new Rust app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app   # then: cd my-app && nsh run
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat   # an AI chat app, in TSX
```

It has a sidebar, pages, saved settings with light and dark, and UI tests. Build on its structure: a page is a file in
`src/pages/`, a variant of `Page` in `src/lib.rs` and its line in each `match`. Source:
<https://github.com/caoxing9/nsh-shadcn/tree/main/templates/app>.

## Install

```sh
cargo add nsh-shadcn   # a Rust app
nsh add nsh-shadcn     # any NSH app, TSX included
```

nsh-shadcn is Rust, so a TSX app needs the Rust toolchain too (<https://rustup.rs>): the first `nsh run` builds it.
The app's `nsh-core` and `nsh-base` must have the version nsh-shadcn depends on (0.x versions do not mix).

## Look things up, do not guess

- **Rust**: the crate's source, `~/.cargo/registry/src/*/nsh-shadcn-<version>/src/ui/<family>/`. `mod.rs` has the
  constructors; each component's file has its props, events and, at the top, where it differs from shadcn.
- **TSX**: `.nsh/types/nsh-shadcn.d.ts`, written by `nsh check`: every component, prop and event, typed.
- **A component**: `https://caoxing9.github.io/nsh-shadcn/components/<id>.md` (`<id>` is shadcn's file name:
  `button`, `dropdown-menu`): a Rust and a TSX example, the constructors, every prop and event with its types and
  default, and where it differs from shadcn. Read the page before the first use of a component. The index is
  <https://caoxing9.github.io/nsh-shadcn/llms.txt>; the built-in icons' names are in
  <https://caoxing9.github.io/nsh-shadcn/icons.md>.
- **A whole Rust app**: the starter's code, at the top of
  <https://caoxing9.github.io/nsh-shadcn/llms-full.txt> (long: every page above in one file): how sidebar, pages, state,
  settings and tests fit together.
- **A whole TSX app**: <https://raw.githubusercontent.com/caoxing9/nsh-shadcn/main/examples/tsx/App.tsx>, and the
  differences from shadcn's React API in the `README.md` beside it.

## Rust

```rust
use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

#[component]
fn Profile() -> impl IntoElement {
    let saved = signal(0);
    ui::card()
        .app_class("max-w-sm")
        .child(ui::card_header().child(ui::card_title("Profile")))
        .child(
            ui::card_content()
                .child(text(move || format!("Saved {} times", saved.get())).text_sm()),
        )
        .child(
            ui::card_footer()
                .app_class("gap-2")
                .child(ui::button("Save").on_press(move || saved.update(|n| *n += 1)))
                .child(ui::button("Cancel").outline())
                .child(ui::icon_button(IconName::Plus, "Add").ghost()),
        )
}
```

- A constructor per part takes what the part must have (`badge("New")`, `card_title("Profile")`); the rest are setters
  named as shadcn's props (`.variant(ButtonVariant::Outline)`), with shorthands for enums (`.outline()`, `.sm()`).
- A prop that changes takes a closure reading signals: `.disabled(move || busy.get())`.
- Restyle with `.app_class("…")`, shadcn's `className`: its classes come last and win.
- A view of the app's own with a component's look: `button_variants(ButtonVariant::Outline, ButtonSize::Sm)`,
  `badge_variants(..)`, `toggle_variants(..)`, `NAVIGATION_MENU_TRIGGER_STYLE`.

## TSX

```tsx
import { signal, View } from "nsh";
import { Button, Dialog, DialogContent, DialogHeader, DialogTitle, Field, FieldLabel, Input } from "nsh-shadcn";

export function Rename() {
  const name = signal("Ada");
  return (
    <Dialog trigger={<Button label="Rename" variant="outline" size="sm" />}>
      <DialogContent class="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle text="Rename" />
        </DialogHeader>
        <View class="gap-4">
          <Field>
            <FieldLabel label="Name" />
            <Input value={name()} onChange={(e) => name.set(e.value)} />
          </Field>
        </View>
      </DialogContent>
    </Dialog>
  );
}
```

- A component's text is a prop, not children: `label` on Button, Badge, FieldLabel, TabsTrigger and menu items, `title`
  on CardTitle, `text` on DialogTitle and Label. Children are elements only.
- `class`, not `className`; the app's classes win.
- Events carry an object: `onChange={(e) => …e.value}`, `onCheckedChange={(e) => …e.checked}`,
  `onOpenChange={(e) => …e.open}`. A press is `onPress`.
- `asChild` triggers are props: `<Dialog trigger={<Button … />}>`.
- `buttonVariants({ variant, size })`, `badgeVariants(..)`, `toggleVariants(..)` and `navigationMenuTriggerStyle()` give
  the app's own `<View class={…}>` a component's look.
- Every control has a name for screen readers: inside a `field()`, its `field_label`'s text; elsewhere set
  `accessibility_label` (`accessibilityLabel`), also on an icon-only `dropdown_menu_trigger`. A resizable group's handle
  is called "Resize" (`handle_accessibility_label`).
- Signals, not React state: `const open = signal(false)`, read `open()`, write `open.set(true)`.

## Blocks

For a dashboard, a login or sign-up page, a settings dialog or an app shell with a sidebar, start from shadcn's block of
it in Rust. Each is one file that compiles on its own:
`curl -fsSL https://caoxing9.github.io/nsh-shadcn/blocks/<id>.rs -o src/<id_in_snake_case>.rs`, then `mod` it and draw its
`page()` in a `view().flex_1()`. The ids: `dashboard`, `login-card`, `login-split`, `login-muted`, `login-photo-card`,
`login-email` (`signup-…` has the same five), `sidebar-collapsible`, `sidebar-file-tree`, `sidebar-calendar`,
`sidebar-right`, `settings-dialog`. `cargo add` the crates its `use` lines name (`nsh-base`; `nsh-icon` and
`nsh-icon-tabler` for the dashboard, `nsh-icon` and `nsh-icon-lucide` for the settings dialog).
`sidebar_provider().sidebar_width(Points(288.0))` sets a sidebar's width.

## Icons

`IconName` (`"plus"` in TSX) holds only the icons shadcn's own components use. For any other, add a set
(`nsh add nsh-icon-lucide`, or `cargo add`) and give its icon to the same `icon` prop: `.icon(Some(Lucide::Rocket))`,
`icon={Rocket}`. `.icon(None::<IconName>)` / `icon={null}` is no icon. `leading` on Button is for content that is not an
icon (a picture, a spinner). Never draw an icon with an emoji or a character.

## An agent's work

- What it did: `trace()` of `trace_line()`s (`trace_icon`, `trace_title`, `trace_description`; `.running()`, `.error()`,
  `.pending()`), a line with details in a `trace_collapsible`. Reasoning, tool calls, sources and plans are all Traces.
- Code, output and diffs: `code_block()` with `code_block_content().code(source)`; line by line with
  `code_block_line` for added, removed and highlighted lines.
- What it wrote: `markdown(move || reply.get()).streaming(move || busy.get())`, `.size(MarkdownSize::Sm)` in a message.
  Give it the growing text; it makes again only the blocks that changed. A pressed link is reported (`on_link_press`),
  not opened: a model wrote its address. Do not split the text into components of your own.
- Where the user writes: `InputGroupTextarea` (or `Textarea`) with `submitOnReturn`: Return sends, Shift+Return breaks
  the line.
- A whole agent UI to start from: `templates/chat` (streaming, tools, questions, stop, retry, saved conversations).
- Questions to the user: `questionnaire()` of `questionnaire_item("name")`s. It keeps the answers, validates and moves
  between questions; `on_submit` gives a `QuestionnaireAnswer { name, values, status }` per item. A choice's text is its
  `label` and `description`. `use_questionnaire()` is its handle, for controls of your own.

## Items and long lists

- Select, Combobox and Command take `items` as data. Draw a row with `.render_item(|entry: &SelectEntry| ..)`
  (`renderItem={(entry) => …}`): the row keeps its check and states, Select's trigger shows the chosen item so too.
  Command's entry is `CommandEntry`.
- A table that sorts, selects, resizes or has hundreds of rows: `data_table(state, rows, columns)`, `state` a signal of
  `DataTableState` (`.without_pages()` to scroll through all), `rows` a signal of `Vec<impl DataTableRow>`, `columns`
  `DataTableColumn::new("email", "Email").size(200.0).sortable().pinned(ColumnPin::Left).render_cell(|cell| ..)`;
  `.selectable(true)`, and a height (`h-[400px]`). TSX: `<DataTable columns data sorting onSortingChange … />`, whose app
  sorts the rows itself.
- Rows it cannot draw: NSH's `list(count, |at| table_row()..)` (TSX `<List>`) in `table_body`'s place,
  `.app_class("flex-1")`, in a table with a height (`h-[400px]`). `table_body` makes every row at once.

## Forms

- `use_form(values)` keeps a struct of values and their errors: `.rule("email", |v| validate::required(&v.email, ".."))`
  (`validate::{required, email, min_length, max_length}`, or any closure giving `Option<SharedString>`),
  `.validate_on(ValidateOn::Blur)`. Wire a Field with `form.with(..)`, `form.set("email", |v| ..)`, `form.blur("email")`,
  `form.invalid("email")` and `form.field_error("email")`; `form.submit(|v| ..)` runs only when every rule passes, and
  `form.set_error(..)` shows a server's answer.
- TSX: values in signals, `validate(value, { required, email, minLength: { length, message } })` gives `FieldError`'s
  `errors`; mount it with `<If when={errors().length > 0}>`.
- A checkbox over a group of others is `.indeterminate(move || some.get() && !all.get())` (`indeterminate={…}`), not
  Radix's `checked="indeterminate"`.

## Classes

NSH parses Tailwind 4 itself, and drops a class it does not know with a log line. It has no `calc()`, `peer-*`, `has-*`,
`[&_svg]:…` or other descendant selectors, and no `before:` / `after:`. `border` needs its color: `border
border-border`. Flex items do not shrink by default: give text that must wrap or truncate `min-w-0 shrink`.
Use the theme's tokens (`bg-background`, `text-muted-foreground`), never fixed colors, so dark mode and themes work.
The app's root view needs `bg-background text-foreground`.

## Theme

```rust
use nsh_shadcn::theme::{self, BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
theme::apply_css(include_str!("theme.css"))?; // as shadcn's theme editor or tweakcn exports it
```

Without Rust, set shadcn's `cssVars` JSON as `"theme"` in `nsh.json`, or call NSH's `setTheme(json)`.

## Style

shadcn's styles, over any theme: `nsh_shadcn::style::Style::{Vega, Nova, Maia, Lyra, Mira, Luma, Rhea, Sera}`, and
`Style::NewYork`, the default. `Style::Nova.apply()` in `App`'s body or a listener; in TSX `setStyle("nova")`.

Only these follow it: Button, Input, Textarea, Card, Badge, Checkbox, Switch, Radio Group, Select, Tabs, Dialog,
Dropdown Menu, Popover, Tooltip, Alert, Pagination, Carousel's arrows, Collapsible's trigger, and Data Table's
checkboxes and sort buttons. The rest keep New York's look: tell the user before you pick a style for an app that uses others (Sheet, Field, Table, Sidebar, …).
Classes of the app's own that assume New York's sizes (`h-9`, `px-6`) do not follow. `button_variants(..)`,
`badge_variants(..)`, `input_classes()` and `textarea_classes()` are the style's: read them in a closure
(`.app_class(move || Some(button_variants(..)))`). Sera shows labels in capitals, and a test's `press("Save")` on text
sees `SAVE`.

## Glass

Menus are solid by default. `nsh_shadcn::style::MenuColor::Translucent.apply()`, in TSX `setMenuColor("translucent")`
(`"default"` goes back), makes them frosted glass, with any style: Dropdown Menu, Context Menu, Menubar, Select and
Combobox. It is shadcn's `menuColor`; a destructive item is then in the text color, as in shadcn. On Linux, which draws
no blur, and as a sheet on a phone they stay solid.

Anything else is glass by its classes: a translucent background and a blur, on what draws the panel.

- `card()`, `popover_content()`, `dialog_content()`: `.app_class("bg-popover/70 backdrop-blur-2xl")`, in TSX `class`.
- One menu: `popup_class` (`popupClass`) on `dropdown_menu()`, `context_menu()` and `menubar_menu(..)`. Their
  `content_class` is on the view inside the panel, for a width. On Select and Combobox `content_class` is the panel's.
- Liquid Glass (iOS 26, macOS 26, Android 13 and later): add `glass`, and keep the blur for the other systems:
  `bg-popover/40 backdrop-blur-2xl glass rounded-2xl border-transparent`. An opaque background hides it.

These classes have no fallback of their own: on Linux, and on Android before 12, what is behind shows through sharp. Give
an app that runs there a solid background instead.

## Check

`nsh check` (types), `nsh test` (headless UI tests), and look for "unknown class" lines in the log of `nsh run`.
