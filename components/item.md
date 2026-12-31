# Item

> A versatile component for displaying content with media, title, description, and actions. shadcn/ui's Item for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/item/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/item.rs · shadcn/ui: https://ui.shadcn.com/docs/components/item · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn item() -> View {
    let open = |title: &'static str, description: &'static str| {
        ui::item_content()
            .child(ui::item_title(title))
            .child(ui::item_description(description))
    };
    view()
        .gap_8()
        .child(section(
            "Demo",
            view()
                .app_class(cls("flex w-full max-w-md flex-col gap-6"))
                .child(
                    ui::item()
                        .outline()
                        .child(open(
                            "Basic Item",
                            "A simple item with title and description.",
                        ))
                        .child(ui::item_actions().child(ui::button("Action").outline().sm())),
                )
                .child(
                    ui::item()
                        .outline()
                        .sm()
                        .href("#")
                        .child(
                            ui::item_media()
                                .icon(Some(IconName::BadgeCheck))
                                .icon_class("size-5"),
                        )
                        .child(
                            ui::item_content()
                                .child(ui::item_title("Your profile has been verified.")),
                        )
                        .child(ui::item_actions().child(ui::icon(IconName::ChevronRight))),
                ),
        ))
        .child(section(
            "Variants",
            view()
                .app_class(cls("flex flex-col gap-6"))
                .child(
                    ui::item()
                        .child(open(
                            "Default Variant",
                            "Standard styling with subtle background and borders.",
                        ))
                        .child(ui::item_actions().child(ui::button("Open").outline().sm())),
                )
                .child(
                    ui::item()
                        .outline()
                        .child(open(
                            "Outline Variant",
                            "Outlined style with clear borders and transparent background.",
                        ))
                        .child(ui::item_actions().child(ui::button("Open").outline().sm())),
                )
                .child(
                    ui::item()
                        .muted()
                        .child(open(
                            "Muted Variant",
                            "Subdued appearance with muted colors for secondary content.",
                        ))
                        .child(ui::item_actions().child(ui::button("Open").outline().sm())),
                ),
        ))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// An item: `item().child(item_content()..).child(item_actions()..)`.
pub fn item() -> ItemElement;
// ItemElement: .outline() .muted() .sm()
/// Items in a list.
pub fn item_group() -> ItemGroupElement;
/// A line between the items of a group.
pub fn item_separator() -> ItemSeparatorElement;
/// An item's picture: an icon, an avatar, an image.
pub fn item_media() -> ItemMediaElement;
/// An item's title and description.
pub fn item_content() -> ItemContentElement;
/// An item's title.
pub fn item_title(title: impl Into<SharedString>) -> ItemTitleElement;
/// An item's description, under its title.
pub fn item_description(description: impl Into<SharedString>) -> ItemDescriptionElement;
/// An item's buttons, at its end.
pub fn item_actions() -> ItemActionsElement;
/// A row across the top of an item.
pub fn item_header() -> ItemHeaderElement;
/// A row across the bottom of an item.
pub fn item_footer() -> ItemFooterElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Button, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "nsh-shadcn";

export function ItemExample() {
  return (
    <ItemGroup class="gap-4">
      <Item variant="outline">
        <ItemMedia variant="icon" icon="badge-check" />
        <ItemContent>
          <ItemTitle title="Your profile has been verified." />
          <ItemDescription description="It shows on your public page." />
        </ItemContent>
        <ItemActions>
          <Button label="Open" size="sm" variant="outline" />
        </ItemActions>
      </Item>
    </ItemGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Item

shadcn's Item: a row of media, a title and description, and actions.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "outline" \| "muted"` | `ItemVariant` | `"default"` | `default`, `outline` or `muted`. |
| `size` | `"default" \| "sm"` | `ItemSize` | `"default"` | `default` or `sm`. |
| `href` | `string \| null` | `Option<SharedString>` |  | Where the item goes (shadcn's `asChild` with an `<a href>`): given when the item is made, it is a link, which presses open and hovers highlight. |
| `children` | `JSX.Element` | `.child(..)` |  | Its media, content, actions, header and footer. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | An item with an `href` was pressed. |

### ItemGroup

shadcn's ItemGroup: items in a column, a list for screen readers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### ItemSeparator

shadcn's ItemSeparator: a horizontal `super::Separator` between the items of a group.

### ItemMedia

shadcn's ItemMedia: the icon, avatar or image at an item's start.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "icon" \| "image"` | `ItemMediaVariant` | `"default"` | `default`, `icon` (a tile) or `image`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon. |
| `iconClass` | `string \| null` | `Option<SharedString>` |  | The app's classes of the icon (`size-5`). |
| `src` | `string \| ImageAsset \| null` | `Option<ImageSrc>` |  | An image, filling the media (the `image` variant's). |
| `children` | `JSX.Element` | `.child(..)` |  | Other media: an avatar. |

### ItemContent

shadcn's ItemContent: the title and description, taking the room left.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### ItemTitle

shadcn's ItemTitle.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `title` | `string \| null` | `Option<SharedString>` |  | The title. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the title (a badge). |

### ItemDescription

shadcn's ItemDescription: muted text under the title, two lines at most.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `description` | `string \| null` | `Option<SharedString>` |  | The description, on two lines at most. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the description. |

### ItemActions

shadcn's ItemActions: buttons at an item's end.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### ItemHeader

shadcn's ItemHeader: a row across the item's top.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### ItemFooter

shadcn's ItemFooter: a row across the item's bottom.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

## Where it differs from shadcn/ui in the browser

- `border` is `border border-border` where shadcn relies on its global `* { @apply border-border }` (the icon media's).
- `[a]:transition-colors [a]:hover:bg-accent/50` style an item that is a link (`asChild` with an `<a>`): an item given an `href` is one (`nsh_base`'s `Link`), and takes them.
- `ItemMedia`'s `group-has-[[data-slot=item-description]]/item:translate-y-0.5` and `…:self-start` move the media to the top of an item that has a description: each [`ItemDescription`] tells the item it is there (a context), and the item's media take the classes.
- `ItemMedia`'s `[&_svg]:pointer-events-none`, the icon variant's `[&_svg:not([class*='size-'])]:size-4` and the image variant's `[&_img]:size-full [&_img]:object-cover` style its icon and image: NSH has no descendant selectors, so the `icon` and `src` props place them with those classes (an icon of the default variant is Lucide's 24 points; `iconClass` sizes it, as shadcn's examples do with `className="size-5"`).
- `ItemContent`'s `[&+[data-slot=item-content]]:flex-none` (a second content block keeps its width) is the app's `flex-none` on it.
- `ItemTitle`'s and `ItemDescription`'s `[&>a]:…` style a link in them; a link there takes them as the app's classes.
- `ItemGroup` is a list for screen readers, as its `role="list"`.
