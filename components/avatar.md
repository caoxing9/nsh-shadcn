# Avatar

> An image element with a fallback for representing the user. shadcn/ui's Avatar for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/avatar/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/avatar.rs · shadcn/ui: https://ui.shadcn.com/docs/components/avatar · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn avatar() -> View {
    view()
        .gap_8()
        .child(section(
            "Demo",
            view()
                .app_class(cls("flex flex-row flex-wrap items-center gap-12"))
                .child(ui::avatar("CN").alt("@shadcn"))
                .child(
                    ui::avatar("ER")
                        .alt("@evilrabbit")
                        .app_class(cls("rounded-lg")),
                )
                .child(
                    ui::avatar_group()
                        .app_class(cls("grayscale"))
                        .child(ui::avatar("CN").alt("@shadcn"))
                        .child(ui::avatar("LR").alt("@maxleiter"))
                        .child(ui::avatar("ER").alt("@evilrabbit")),
                ),
        ))
        .child(section(
            "Sizes",
            row()
                .gap_4()
                .child(ui::avatar("CN").alt("@shadcn").sm())
                .child(ui::avatar("CN").alt("@shadcn"))
                .child(ui::avatar("CN").alt("@shadcn").lg()),
        ))
        .child(section(
            "Badge",
            row()
                .gap_6()
                .child(
                    ui::avatar("CN")
                        .alt("@shadcn")
                        .sm()
                        .child(ui::avatar_badge()),
                )
                .child(
                    ui::avatar("CN")
                        .alt("@shadcn")
                        .child(ui::avatar_badge().app_class(cls("bg-green-600 dark:bg-green-800"))),
                )
                .child(
                    ui::avatar("CN")
                        .alt("@shadcn")
                        .lg()
                        .child(ui::avatar_badge().icon(Some(IconName::Plus))),
                ),
        ))
        .child(section(
            "Group with count",
            row().child(
                ui::avatar_group()
                    .child(ui::avatar("CN").alt("@shadcn"))
                    .child(ui::avatar("LR").alt("@maxleiter"))
                    .child(ui::avatar("ER").alt("@evilrabbit"))
                    .child(ui::avatar_group_count("+3")),
            ),
        ))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// An avatar showing `fallback` (initials: "CN") while its picture loads, when it fails and without one: `avatar("CN").src(Some(url.into()))`.
pub fn avatar(fallback: impl Into<SharedString>) -> AvatarElement;
// AvatarElement: .sm() .lg()
/// A dot at an avatar's bottom right: `avatar("CN").child(avatar_badge())`.
pub fn avatar_badge() -> AvatarBadgeElement;
/// Avatars overlapping in a row.
pub fn avatar_group() -> AvatarGroupElement;
/// The count of the people an avatar group leaves out: `avatar_group_count("+3")`.
pub fn avatar_group_count(count: impl Into<SharedString>) -> AvatarGroupCountElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Avatar, AvatarGroup, AvatarGroupCount } from "nsh-shadcn";

export function AvatarExample() {
  return (
    <View class="flex-row items-center gap-6">
      <Avatar src="https://github.com/shadcn.png" alt="@shadcn" fallback="CN" />
      <Avatar fallback="ER" size="lg" />
      <AvatarGroup accessibilityLabel="Members">
        <Avatar fallback="CN" />
        <Avatar fallback="LR" />
        <AvatarGroupCount count="+3" />
      </AvatarGroup>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Avatar

shadcn's Avatar: a round picture of a person, or their initials.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `src` | `string \| ImageAsset \| null` | `Option<ImageSrc>` |  | The picture (shadcn's `AvatarImage` `src`): a URL, an `asset:/` URI, a `data:` URI. It shows once it has loaded. |
| `alt` | `string \| null` | `Option<SharedString>` |  | Who it is (the image's `alt`): what screen readers say. |
| `fallback` | `string \| null` | `Option<SharedString>` |  | What shows while the picture loads, when it fails and without one (shadcn's `AvatarFallback`): initials, "CN". |
| `size` | `"default" \| "sm" \| "lg"` | `AvatarSize` | `"default"` | `default`, `sm` or `lg`. |
| `imageClass` | `string \| null` | `Option<SharedString>` |  | The app's classes of the image (`AvatarImage`'s `className`). |
| `fallbackClass` | `string \| null` | `Option<SharedString>` |  | The app's classes of the fallback (`AvatarFallback`'s `className`). |
| `children` | `JSX.Element` | `.child(..)` |  | What shows over the picture: an `AvatarBadge`. |

### AvatarBadge

shadcn's AvatarBadge: a dot at the bottom right of the `Avatar` it is in (a presence, a count), sized by the avatar's size.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon in the badge (none on a small avatar). |
| `children` | `JSX.Element` | `.child(..)` |  | Content of the badge. |

### AvatarGroup

shadcn's AvatarGroup: avatars overlapping in a row, each ringed in the background color.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say of the group ("Ada, Grace and 5 others"). |
| `children` | `JSX.Element` | `.child(..)` |  | The avatars, and an `AvatarGroupCount` last. |

### AvatarGroupCount

shadcn's AvatarGroupCount: a round count of the people a group leaves out, after its avatars.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `count` | `string \| null` | `Option<SharedString>` |  | The count: "+3". |
| `size` | `"default" \| "sm" \| "lg"` | `AvatarSize` | `"default"` | The size of the group's avatars (shadcn reads it from them). |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon in place of the count. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the count. |

## Where it differs from shadcn/ui in the browser

- shadcn's `AvatarImage` and `AvatarFallback` are parts `nsh_base`'s avatar draws itself: here they are the avatar's `src` / `alt` and `fallback` props, their classes its image and fallback classes (`imageClass` and `fallbackClass` add the app's, as their `className`).
- `data-[size=lg]:size-10 data-[size=sm]:size-6` and the `group-data-[size=…]/avatar:` classes of the fallback and the badge follow the `size` prop (the avatar tells its badge its size: a context).
- `AvatarGroup`'s `*:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background` ring the avatars in it: the group tells them they are in one (a context), and they take the classes.
- `AvatarGroupCount`'s `group-has-data-[size=…]/avatar-group:` classes follow its own `size` prop (NSH cannot look at its siblings), and its `[&>svg]:…` sizes the `icon` prop's icon.
- `AvatarBadge`'s `[&>svg]:…` sizes the `icon` prop's icon.
- `AvatarGroup` shows every avatar it holds (`nsh_base`'s group would show three by default).
