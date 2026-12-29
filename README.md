# nsh-shadcn

[![nsh-shadcn: shadcn/ui, drawn natively](https://caoxing9.github.io/nsh-shadcn/og.png)](https://caoxing9.github.io/nsh-shadcn/)

**nsh-shadcn is [shadcn/ui](https://ui.shadcn.com) for native Rust apps, on desktop and mobile**: the same components,
variants, sizes and look, drawn with native views on macOS, iOS, Android, Windows, Linux and the web by
[NSH (Native Shell)](https://nsh.dev).

It is an [nshm](https://nsh.dev/docs/nshm.md): one Rust crate that a Rust app calls and a TSX app imports.

**Live demo and docs: <https://caoxing9.github.io/nsh-shadcn/>**: every component running in the browser on NSH's web
runtime, with how to use it.

The docs in other languages:
[简体中文](https://caoxing9.github.io/nsh-shadcn/zh-CN/) ·
[日本語](https://caoxing9.github.io/nsh-shadcn/ja/) ·
[한국어](https://caoxing9.github.io/nsh-shadcn/ko/) ·
[Русский](https://caoxing9.github.io/nsh-shadcn/ru/) ·
[Deutsch](https://caoxing9.github.io/nsh-shadcn/de/) ·
[Français](https://caoxing9.github.io/nsh-shadcn/fr/) ·
[Español](https://caoxing9.github.io/nsh-shadcn/es/) ·
[Português](https://caoxing9.github.io/nsh-shadcn/pt-BR/)

> Status: every component of shadcn/ui's new-york-v4 registry except `form` (it is react-hook-form), and the ones
> shadcn has added since (Trace, Code Block, Questionnaire), each checked against shadcn's own rendering in light and
> dark. See [DESIGN.md](https://github.com/caoxing9/nsh-shadcn/blob/main/DESIGN.md) for how a component is ported and
> verified, and each component's module doc for where NSH differs from the browser.

## Start an app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

A Rust app to build on ([`templates/app`](https://github.com/caoxing9/nsh-shadcn/tree/main/templates/app)): a sidebar
that collapses to icons and is a sheet on a phone, pages, settings (light, dark, shadcn's theme colors) kept across
launches, UI tests, and an `AGENTS.md` for coding agents. It needs [Rust](https://rustup.rs) and the
[NSH CLI](https://nsh.dev/docs/installation); on Windows, run it in Git Bash. To add nsh-shadcn to an app you have, see
[Install](#install).

An AI chat app, in TSX:

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

[`templates/chat`](https://github.com/caoxing9/nsh-shadcn/tree/main/templates/chat) streams replies as Markdown, shows
the model's thoughts and tool calls, lets it ask the user questions, and keeps the conversations. It starts with a demo
model that needs no network; its settings take any server with OpenAI's chat API, Ollama on the same machine included.

Guides: [a Rust desktop app](https://caoxing9.github.io/nsh-shadcn/guides/rust-desktop-app/), step by step;
[an AI chat app](https://caoxing9.github.io/nsh-shadcn/guides/ai-chat-app/);
[the options for shadcn/ui in Rust](https://caoxing9.github.io/nsh-shadcn/blog/shadcn-ui-in-rust/) and when to choose
which.

## In a Rust app

```rust
use nsh_core::prelude::*;
use nsh_shadcn as ui;

#[component]
fn Toolbar() -> impl IntoElement {
    view()
        .flex_row()
        .gap_2()
        .child(ui::button("Save").on_press(|| {}))
        .child(ui::button("Cancel").outline())
        .child(ui::button("Delete").destructive().sm())
}
```

## Install

```sh
cargo add nsh-shadcn   # a Rust app
nsh add nsh-shadcn     # any NSH app, TSX included
```

nsh-shadcn is Rust, so a TSX app needs the Rust toolchain too ([rustup.rs](https://rustup.rs)): the first `nsh run`
builds it, later runs reuse the build.

With an AI coding agent, `npx skills add caoxing9/nsh-shadcn` adds a
[skill](https://github.com/caoxing9/nsh-shadcn/blob/main/skills/nsh-shadcn/SKILL.md) that tells it how the components
differ from shadcn's React ones. Every component also has a Markdown page with its examples, props and events, at its
docs address with `.md` ([`components/button.md`](https://caoxing9.github.io/nsh-shadcn/components/button.md);
[`llms.txt`](https://caoxing9.github.io/nsh-shadcn/llms.txt) is the index).

## In a TSX app

```tsx
import { mount, signal, View } from "nsh";
import { Button, Card, CardContent, CardHeader, CardTitle, Field, FieldLabel, Input, Toaster, toast } from "nsh-shadcn";

function App() {
  const name = signal("Ada");
  return (
    <View class="flex-1 bg-background text-foreground p-6">
      <Card>
        <CardHeader>
          <CardTitle title="Profile" />
        </CardHeader>
        <CardContent>
          <Field>
            <FieldLabel label="Name" />
            <Input value={name()} onChange={(e) => name.set(e.value)} />
          </Field>
          <Button label="Save" size="sm" onPress={() => toast.success("Saved", { description: name() })} />
        </CardContent>
      </Card>
      <Toaster />
    </View>
  );
}

mount(App);
```

Props and values are shadcn's (`variant="outline"`, `size="icon-sm"`); a component's text is a prop (`label`,
`title`, `text`) since NSH shows text only in a `<Text>`. [`examples/tsx`](https://github.com/caoxing9/nsh-shadcn/tree/main/examples/tsx) is a runnable app (a
settings screen with tabs, a form, a select, switches, a dialog, a dropdown menu, toasts and dark mode, with its UI
test) and lists every difference from shadcn's React API. To start an app:

```sh
nsh init my-app --template ts && cd my-app && nsh add nsh-shadcn
```

## Restyling a component

As in shadcn, pass Tailwind classes: they come after the component's own, so they win. No `tailwind-merge` needed.

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

```tsx
<Button label="Upgrade" class="rounded-full bg-blue-600 px-6 hover:bg-blue-700" />
```

For a view of your own that looks like a button, a badge or a toggle, shadcn's class functions are here too:
`button_variants(ButtonVariant::Outline, ButtonSize::Sm)` in Rust, `buttonVariants({ variant: "outline", size: "sm" })`
in TSX.

To change every component at once, change the theme instead. For a look of your own from the ground up, build on
[`nsh-base`](https://crates.io/crates/nsh-base), the unstyled behavior these components use.

## Icons

The icons shadcn's own components use are built in: `.icon(IconName::Plus)`, `icon="plus"`. Every `icon` prop also takes
an icon of the [`nsh-icon`](https://github.com/native-shell/nsh-icon) sets (all of Lucide, Heroicons, Tabler, Phosphor,
…) or any SVG drawn with `currentColor`, and sizes and colors it as its own:

```rust
use nsh_icon_lucide::Lucide; // cargo add nsh-icon-lucide

ui::button("Launch").icon(Some(Lucide::Rocket))
```

```tsx
import { Rocket } from "nsh-icon-lucide"; // nsh add nsh-icon-lucide

<Button label="Launch" icon={Rocket} />
```

## Rows of your own, and long lists

Select, Combobox and Command take their items as data. `render_item` (`renderItem`) draws a row your way, an avatar and a
name or a title over a description; Select's trigger shows the chosen item the same way:

```rust
ui::select(people).render_item(|person: &ui::SelectEntry| {
    view().flex_row().items_center().gap_2().child(ui::avatar("AL")).child(text(person.title.clone()))
})
```

A `TableBody` makes every row it holds. For hundreds of rows or more, use `data_table`, which makes only the rows in view.
It is shadcn's Data Table guide as a component: titles that sort (Shift-press adds a column to the sort), columns that
resize and stay pinned at a side, a column of checkboxes:

```rust
let state = signal(ui::DataTableState::new().without_pages());

ui::data_table(state, payments, vec![
    ui::DataTableColumn::new("email", "Email").sortable(),
    ui::DataTableColumn::new("status", "Status").size(130.0).render_cell(|cell| ui::badge(cell.text.clone())),
    ui::DataTableColumn::new("amount", "Amount").size(120.0).align_end().sortable().pinned(ui::ColumnPin::Right),
])
.selectable(true)
.app_class("h-[400px]")
```

For rows of any other shape, put NSH's virtualized `list` in `TableBody`'s place:

```rust
ui::table()
    .app_class("h-[400px]")
    .child(ui::table_header().child(ui::table_row().child(ui::table_head("Name"))))
    .child(
        list(move || rows.with(Vec::len), move |at| {
            ui::table_row().child(ui::table_cell("").text(move || rows.with(|r| Some(r[at.index()].name.clone()))))
        })
        .app_class("flex-1"),
    )
```

## Forms

`Field` draws a field and its error; `use_form` keeps the values and says when there is one. Rules are closures over the
values, checked on submit, on blur or on change, and after that as the user types:

```rust
use nsh_shadcn::{self as ui, ValidateOn, validate};

let form = ui::use_form(SignUp::default())
    .validate_on(ValidateOn::Blur)
    .rule("email", |v| validate::required(&v.email, "Enter your email."))
    .rule("repeat", |v| (v.repeat != v.password).then(|| "The passwords differ.".into()));

ui::field()
    .invalid(move || form.invalid("email"))
    .child(ui::field_label("Email"))
    .child(
        ui::input()
            .value(move || Some(form.with(|v| v.email.clone())))
            .on_change(move |text: &SharedString| form.set("email", |v| v.email = text.clone()))
            .on_blur(move || form.blur("email")),
    )
    .child(form.field_error("email"));

ui::button("Sign up").on_press(move || { form.submit(|v| sign_up(v)); });
```

TSX keeps its values in signals and has the checks as a function: `validate(email(), { required: "…", email: "…" })`
gives `FieldError`'s `errors`.

## Theming

shadcn's themes, while the app runs (`nsh_shadcn::theme`): a base color (`neutral`, `stone`, `zinc`, `gray`, `slate`,
`mauve`, `olive`, `mist`, `taupe`), an accent theme over it (`blue`, `rose`, …, the "Theme" of shadcn's picker) and a
`--radius`, with shadcn's exact oklch values for light and dark; or a theme of your own, as shadcn's theme editor or
tweakcn exports it (CSS or JSON).

```rust
use nsh_shadcn::theme::{self, BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
theme::apply_css(include_str!("theme.css"))?; // `:root { --primary: oklch(…); … } .dark { … }`
```

Every component follows at once, in both appearances. A fixed theme can also go in `nsh.json`'s `"theme"`
(`ThemeConfig::to_json()` writes one), and a TSX app sets one with NSH's `setTheme(json)`. The components'
`rounded-md` and the other steps follow `--radius` once a theme from here is applied (NSH 0.10; see DESIGN.md).

### Styles

shadcn's styles, the looks its `create` page offers (`nsh_shadcn::style`): `Vega`, `Nova`, `Maia`, `Lyra`, `Mira`,
`Luma`, `Rhea` and `Sera`, beside `NewYork`, the default and the look of every component. A theme sets the colors and
the radius, a style the heights, paddings, corners, borders and text sizes; an app picks one at its start or while it
runs, with any theme.

```rust
use nsh_shadcn::style::Style;

Style::Nova.apply(); // TSX: setStyle("nova")
```

**These follow the style**: Button, Input, Textarea, Card, Badge, Checkbox, Switch, Radio Group, Select, Tabs, Dialog,
Dropdown Menu, Popover, Tooltip and Alert, with Pagination, Carousel's arrows, Collapsible's trigger and Data Table's
checkboxes and sort buttons, which draw as those. **Every other component keeps New York's look in every style** (Sheet, Alert Dialog, Field, Input Group,
Combobox, Context Menu, Table, Sidebar, …), so an app that uses those next to the ones above shows two looks.

| Nova | Luma | Sera |
|---|---|---|
| ![The components in Nova](https://raw.githubusercontent.com/caoxing9/nsh-shadcn/main/screenshots/styles-nova-light.png) | ![The components in Luma](https://raw.githubusercontent.com/caoxing9/nsh-shadcn/main/screenshots/styles-luma-light.png) | ![The components in Sera](https://raw.githubusercontent.com/caoxing9/nsh-shadcn/main/screenshots/styles-sera-light.png) |

## Components

| Family | Components |
|---|---|
| Actions | Button, Button Group, Toggle, Toggle Group |
| Basics | Alert, Aspect Ratio, Avatar, Badge, Breadcrumb, Card, Empty, Item, Kbd, Label, Pagination, Progress, Separator, Skeleton, Spinner, Table, Data Table¹ |
| Forms | Checkbox, Field, Input, Input Group, Input OTP, Native Select, Radio Group, Slider, Switch, Textarea |
| Overlays | Alert Dialog, Dialog, Drawer, Hover Card, Popover, Sheet, Sonner (toasts), Tooltip |
| Menus | Combobox, Command, Context Menu, Dropdown Menu, Menubar, Navigation Menu, Select |
| Layout | Accordion, Calendar, Carousel, Chart, Collapsible, Resizable, Scroll Area, Sidebar, Tabs |
| Chat | Attachment, Bubble, Marker, Message, Message Scroller, Trace, Code Block, Markdown, Questionnaire, Direction |

¹ Data Table is shadcn's guide, not one of its components. Here it is both: the guide's page, composed of Table, Checkbox,
Dropdown Menu, Input and Button on `DataTableState`, a small headless state (sort, filters, hidden, resized and pinned
columns, selection, pages) in place of TanStack Table; and `DataTable`, which draws that state over any number of rows.

Not ported: `form` (a react-hook-form wrapper; Field covers the layout, `use_form` the values and their errors).

## Blocks

[`examples/blocks`](https://github.com/caoxing9/nsh-shadcn/tree/main/examples/blocks): shadcn/ui's blocks, full-window
templates built with these components: a dashboard (a sidebar, metric cards, a chart and a data table), five logins, five
sign-ups, four sidebars (one that collapses to icons, a file tree, a calendar, one on the right) and a settings dialog.
The [Blocks page](https://caoxing9.github.io/nsh-shadcn/blocks/) runs each live and copies its code, one Rust file to
paste into an app. Or `cd examples/blocks && nsh run`; `mod+]` shows the next block.

Compositions, as in shadcn (no component of their own; the gallery shows them): Date Picker (Popover and
Calendar), Typography (classes on text).

## FAQ

**Is there a shadcn/ui for Rust?** This is one, for native apps on desktop and mobile: shadcn/ui's new-york-v4
components with shadcn's own class strings, variants and sizes, as a Rust crate (`cargo add nsh-shadcn`).

**Does it run in a web view?** No. NSH draws native views (AppKit, UIKit, Android views, Win32, GTK 4); on the web,
NSH's web runtime draws them in the page. Tailwind classes are parsed by NSH, not by a browser.

**Can I use it from TypeScript/TSX?** Yes: it is an nshm, so a TSX app on NSH imports it
(`import { Button } from "nsh-shadcn"`) with props named as shadcn's, in camelCase.

**How close is it to shadcn/ui?** Each component is rendered next to shadcn's own markup in a browser, in light and
dark, and compared ([DESIGN.md](https://github.com/caoxing9/nsh-shadcn/blob/main/DESIGN.md)). Where NSH cannot do what
CSS does, the component's docs page lists the difference.

**How is it different from [shadcn-nsh](https://github.com/aningdev/shadcn-nsh)?** They are separate projects with
similar names. nsh-shadcn is a Rust crate, for Rust and TSX apps, that keeps to shadcn/ui: its classes, props and look.
shadcn-nsh is written in TypeScript, for TSX apps: a design system of its own with several themes (shadcn, Apple,
Material, WinUI, …), components beyond shadcn's, and a CLI that copies the source into your app; it needs no Rust
toolchain. Choose nsh-shadcn to write Rust or to match shadcn/ui, shadcn-nsh for TSX with several platform styles.

**How is it different from [nsh-ui](https://github.com/native-shell/nsh-ui)?** Both are Rust crates for Rust and TSX
apps. nsh-ui (the `nsh-longbridge` crate) has a neutral look of its own, changed through design tokens; nsh-shadcn has
shadcn/ui's parts, class strings and themes, so what you, your design files or a coding agent know of shadcn/ui
applies.

**Can I theme it?** Yes, with shadcn's tokens: shadcn's base colors and accent themes from Rust while the app runs
([Theming](#theming)), a theme exported from shadcn's theme editor or tweakcn (CSS or JSON), or `"theme"` in `nsh.json`
set to a file of shadcn `cssVars`. shadcn's styles (Nova, Luma, Sera, …) are there for the components people see most
([Styles](#styles)).

## The docs site

`tools/site.sh` builds it in `site/`: the gallery's web build (`nsh package --target web`) and a page per component
(`components/<id>/`) that runs it live and the same page as Markdown (`components/<id>.md`, `tools/markdown.py`), with `sitemap.xml`, [`llms.txt`](https://caoxing9.github.io/nsh-shadcn/llms.txt)
and `llms-full.txt` for search engines and LLMs. It needs an LLVM with wasm32 support on `PATH` (macOS:
`brew install llvm`).

To publish it, commit `site/` to the `gh-pages` branch. Once GitHub Pages has built it, `python3 tools/indexnow.py`
tells Bing and the other IndexNow engines about every page.

## License

[MIT](https://github.com/caoxing9/nsh-shadcn/blob/main/LICENSE). The components' class strings come from shadcn/ui (MIT) and the built-in
icons from Lucide (ISC); see
[THIRD-PARTY-NOTICES.md](https://github.com/caoxing9/nsh-shadcn/blob/main/THIRD-PARTY-NOTICES.md).
