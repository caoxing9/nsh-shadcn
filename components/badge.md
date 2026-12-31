# Badge

> Displays a badge or a component that looks like a badge. shadcn/ui's Badge for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/badge/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/badge.rs · shadcn/ui: https://ui.shadcn.com/docs/components/badge · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn badge() -> View {
    let count = "h-5 min-w-5 rounded-full px-1 font-mono tabular-nums";
    view()
        .gap_8()
        .child(section(
            "Variants",
            row()
                .child(ui::badge("Badge"))
                .child(ui::badge("Secondary").secondary())
                .child(ui::badge("Destructive").destructive())
                .child(ui::badge("Outline").outline()),
        ))
        .child(section(
            "With icon and counts",
            row()
                .child(
                    ui::badge("Verified")
                        .secondary()
                        .icon(Some(IconName::BadgeCheck))
                        .app_class(cls("bg-blue-500 text-white dark:bg-blue-600")),
                )
                .child(ui::badge("8").app_class(cls(count)))
                .child(ui::badge("99").destructive().app_class(cls(count)))
                .child(ui::badge("20+").outline().app_class(cls(count))),
        ))
        .child(section(
            "With spinner",
            row()
                .gap_4()
                .child(spinner_badge("Syncing", ui::BadgeVariant::Default))
                .child(spinner_badge("Updating", ui::BadgeVariant::Secondary))
                .child(spinner_badge("Processing", ui::BadgeVariant::Outline)),
        ))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A badge: `badge("New")`, `badge("Failed").destructive()`.
pub fn badge(label: impl Into<SharedString>) -> BadgeElement;
// BadgeElement: .secondary() .destructive() .outline() .ghost() .link()
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Badge } from "nsh-shadcn";

export function BadgeExample() {
  return (
    <View class="flex-row flex-wrap gap-2">
      <Badge label="Badge" />
      <Badge label="Secondary" variant="secondary" />
      <Badge label="Destructive" variant="destructive" />
      <Badge label="Verified" variant="outline" icon="badge-check" />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Badge

shadcn's Badge: `<Badge label="New" variant="secondary" />`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the badge. |
| `variant` | `"default" \| "secondary" \| "destructive" \| "outline" \| "ghost" \| "link"` | `BadgeVariant` | `"default"` | `default`, `secondary`, `destructive`, `outline`, `ghost` or `link`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label, 12 points. |
| `invalid` | `boolean` | `bool` | `false` | Marks the badge as invalid (shadcn's `aria-invalid`): a destructive border. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label (a spinner, an icon of the app's sized `size-3`). |

## Where it differs from shadcn/ui in the browser

- `[&>svg]:pointer-events-none [&>svg]:size-3` size an icon in the badge; NSH has no child selectors, so the `icon` prop's icon takes `size-3`.
- `transition-[color,box-shadow]` is `transition`: NSH has no arbitrary transition properties; `transition` animates colors and shadows (the focus ring), as shadcn's list does.
- The `[a&]:hover:…` classes style a badge that is a link (`asChild` with an `<a>`); a badge here is never one, so they are left out.
- `aria-invalid:` is the `invalid` prop's.
