# Breadcrumb

> Displays the path to the current resource using a hierarchy of links. shadcn/ui's Breadcrumb for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/breadcrumb/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/breadcrumb.rs · shadcn/ui: https://ui.shadcn.com/docs/components/breadcrumb · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn breadcrumb() -> View {
    let opened = signal(SharedString::from("none"));
    let link = move |label: &'static str, href: &'static str| {
        ui::breadcrumb_item().child(
            ui::breadcrumb_link(label)
                .href(href)
                .on_press(move || opened.set(SharedString::from(label))),
        )
    };
    view()
        .gap_8()
        .child(section(
            "Demo",
            view().child(
                ui::breadcrumb().child(
                    ui::breadcrumb_list()
                        .child(link("Home", "/"))
                        .child(ui::breadcrumb_separator())
                        .child(
                            ui::breadcrumb_item()
                                .child(ui::breadcrumb_ellipsis().app_class(cls("size-4"))),
                        )
                        .child(ui::breadcrumb_separator())
                        .child(link("Components", "/docs/components"))
                        .child(ui::breadcrumb_separator())
                        .child(ui::breadcrumb_item().child(ui::breadcrumb_page("Breadcrumb"))),
                ),
            ),
        ))
        .child(section(
            "Custom separator",
            view().child(
                ui::breadcrumb().child(
                    ui::breadcrumb_list()
                        .child(link("Home", "/"))
                        .child(ui::breadcrumb_separator().with_icon(IconName::Slash))
                        .child(link("Components", "/components"))
                        .child(ui::breadcrumb_separator().with_icon(IconName::Slash))
                        .child(ui::breadcrumb_item().child(ui::breadcrumb_page("Breadcrumb"))),
                ),
            ),
        ))
        .child(
            text(move || format!("Opened: {}", opened.get()))
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A breadcrumb trail: `breadcrumb().child(breadcrumb_list()..)`.
pub fn breadcrumb() -> BreadcrumbElement;
/// A breadcrumb's items and separators, in a row.
pub fn breadcrumb_list() -> BreadcrumbListElement;
/// A step of a breadcrumb: a link or the page.
pub fn breadcrumb_item() -> BreadcrumbItemElement;
/// A link to a page up the trail: `breadcrumb_link("Home").href("/")`.
pub fn breadcrumb_link(label: impl Into<SharedString>) -> BreadcrumbLinkElement;
/// The page the user is on, at the trail's end.
pub fn breadcrumb_page(label: impl Into<SharedString>) -> BreadcrumbPageElement;
/// The chevron between two steps; `.icon(IconName::Slash)` for another.
pub fn breadcrumb_separator() -> BreadcrumbSeparatorElement;
// BreadcrumbSeparatorElement: .with_icon(icon: impl Into<ImageSrc>)
/// The steps left out, as `…`.
pub fn breadcrumb_ellipsis() -> BreadcrumbEllipsisElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import {
  Breadcrumb,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "nsh-shadcn";

export function BreadcrumbExample() {
  const page = signal("Breadcrumb");
  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink label="Home" onPress={() => page.set("Home")} />
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbEllipsis />
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage label={page()} />
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Breadcrumb

shadcn's Breadcrumb: a navigation landmark named "breadcrumb".

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### BreadcrumbList

shadcn's BreadcrumbList: the steps and separators, in a row that wraps.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### BreadcrumbItem

shadcn's BreadcrumbItem: a step, a link or the page.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### BreadcrumbLink

shadcn's BreadcrumbLink: a page up the trail, muted until hovered.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The link's text. |
| `href` | `string \| null` | `Option<SharedString>` |  | Where it goes: a URL opens outside the app; any other path is the app's to open (`onPress`). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed: a click, a tap, Return or Space. |

### BreadcrumbPage

shadcn's BreadcrumbPage: the page the user is on, a link that goes nowhere (`role="link" aria-disabled aria-current="page"`).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The page's name. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the name. |

### BreadcrumbSeparator

shadcn's BreadcrumbSeparator: a 14-point chevron between two steps, hidden from screen readers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | The Lucide icon between the steps (default `chevron-right`). |
| `children` | `JSX.Element` | `.child(..)` |  | Other content in place of the icon. |

### BreadcrumbEllipsis

shadcn's BreadcrumbEllipsis: `…` for the steps left out, a 36-point square (the trigger of a menu of them, in shadcn's example).

## Where it differs from shadcn/ui in the browser

- `BreadcrumbList`'s `break-words` is left out: NSH breaks a word that does not fit its line on its own.
- `BreadcrumbSeparator`'s `[&>svg]:size-3.5` sizes the separator's icon (the `icon` prop's: `chevron-right` by default, as shadcn's children `?? <ChevronRight />`).
- `BreadcrumbEllipsis`'s `sr-only` "More" is left out: the ellipsis is `aria-hidden` in shadcn, so no screen reader hears it.
- The list and its items are a list for screen readers (`<ol>`, `<li>`).
