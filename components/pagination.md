# Pagination

> Pagination with page navigation, next and previous links. shadcn/ui's Pagination for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/pagination/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/pagination.rs · shadcn/ui: https://ui.shadcn.com/docs/components/pagination · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn pagination() -> View {
    let page = signal(2_u32);
    let link = move |n: u32| {
        ui::pagination_item().child(
            ui::pagination_link(n.to_string())
                .href("#")
                .is_active(move || page.get() == n)
                .on_press(move || page.set(n)),
        )
    };
    view()
        .gap_8()
        .child(
            ui::pagination().child(
                ui::pagination_content()
                    .child(
                        ui::pagination_item().child(
                            ui::pagination_previous()
                                .href("#")
                                .on_press(move || page.update(|p| *p = p.saturating_sub(1).max(1))),
                        ),
                    )
                    .child(link(1))
                    .child(link(2))
                    .child(link(3))
                    .child(ui::pagination_item().child(ui::pagination_ellipsis()))
                    .child(
                        ui::pagination_item().child(
                            ui::pagination_next()
                                .href("#")
                                .on_press(move || page.update(|p| *p = (*p + 1).min(3))),
                        ),
                    ),
            ),
        )
        .child(
            text(move || format!("Page: {}", page.get()))
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A pagination: `pagination().child(pagination_content()..)`.
pub fn pagination() -> PaginationElement;
/// A pagination's items, in a row.
pub fn pagination_content() -> PaginationContentElement;
/// One of a pagination's items: a link, Previous, Next, an ellipsis.
pub fn pagination_item() -> PaginationItemElement;
/// A link to a page: `pagination_link("2").is_active(true)`.
pub fn pagination_link(label: impl Into<SharedString>) -> PaginationLinkElement;
/// The link to the previous page.
pub fn pagination_previous() -> PaginationPreviousElement;
/// The link to the next page.
pub fn pagination_next() -> PaginationNextElement;
/// The pages left out, as `…`.
pub fn pagination_ellipsis() -> PaginationEllipsisElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import {
  Pagination,
  PaginationContent,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
} from "nsh-shadcn";

export function PaginationExample() {
  const page = signal(1);
  return (
    <Pagination>
      <PaginationContent>
        <PaginationItem>
          <PaginationPrevious onPress={() => page.update((n) => Math.max(1, n - 1))} />
        </PaginationItem>
        <Each of={[1, 2, 3]}>
          {(n) => (
            <PaginationItem>
              <PaginationLink label={`${n()}`} isActive={page() === n()} onPress={() => page.set(n())} />
            </PaginationItem>
          )}
        </Each>
        <PaginationItem>
          <PaginationNext onPress={() => page.update((n) => Math.min(3, n + 1))} />
        </PaginationItem>
      </PaginationContent>
    </Pagination>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Pagination

shadcn's Pagination: a navigation landmark named "pagination", its content centered.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### PaginationContent

shadcn's PaginationContent: the items in a row.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### PaginationItem

shadcn's PaginationItem: one item.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### PaginationLink

shadcn's PaginationLink: a page's number as a ghost button, an outline one for the current page.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The page's number. |
| `href` | `string \| null` | `Option<SharedString>` |  | Where it goes: a URL opens outside the app; any other path is the app's to open (`onPress`). |
| `isActive` | `boolean` | `bool` | `false` | The page the user is on: an outline button, and the current page for screen readers. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"icon"` | The button size (default `icon`, a 36-point square). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say, over the label. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed: a click, a tap, Return or Space. |

### PaginationPrevious

shadcn's PaginationPrevious: a chevron and "Previous", a ghost button; screen readers hear "Go to previous page".

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `href` | `string \| null` | `Option<SharedString>` |  | Where it goes. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed: a click, a tap, Return or Space. |

### PaginationNext

shadcn's PaginationNext: "Next" and a chevron, a ghost button; screen readers hear "Go to next page".

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `href` | `string \| null` | `Option<SharedString>` |  | Where it goes. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed: a click, a tap, Return or Space. |

### PaginationEllipsis

shadcn's PaginationEllipsis: `…` for the pages left out, hidden from screen readers.

## Where it differs from shadcn/ui in the browser

- The links' `buttonVariants` are [`crate::Button`]'s, with their own adaptations; `has-[>svg]:px-*` holds for Previous and Next, which always show a chevron.
- Previous and Next take `gap-1 px-2.5 sm:pl-2.5` / `sm:pr-2.5` after the button's classes, as shadcn's `className`; in CSS the button's `has-[>svg]:px-3` outranks a plain class (`:has()` adds to its specificity), so both keep 12 points of padding, as here, where `px-3` comes last.
- The chevrons are 16 points (the button's `[&_svg]:size-4`).
- `PaginationEllipsis`'s `sr-only` "More pages" is left out: the ellipsis is `aria-hidden` in shadcn, so no screen reader hears it.
- The content and its items are a list for screen readers (`<ul>`, `<li>`).
