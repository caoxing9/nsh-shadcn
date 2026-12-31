# Alert

> Displays a callout for user attention. shadcn/ui's Alert for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/alert/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/alert.rs · shadcn/ui: https://ui.shadcn.com/docs/components/alert · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn alert() -> View {
    view()
        .app_class(cls("grid w-full max-w-xl items-start gap-4"))
        .children([
            ui::alert()
                .icon(Some(IconName::CircleCheck))
                .child(ui::alert_title("Success! Your changes have been saved"))
                .child(ui::alert_description(
                    "This is an alert with icon, title and description.",
                ))
                .into_element(),
            ui::alert()
                .icon(Some(IconName::Popcorn))
                .child(ui::alert_title(
                    "This Alert has a title and an icon. No description.",
                ))
                .into_element(),
            ui::alert()
                .destructive()
                .icon(Some(IconName::CircleAlert))
                .child(ui::alert_title("Unable to process your payment."))
                .child(
                    ui::alert_description("")
                        .child(
                            text("Please verify your billing information and try again.")
                                .app_class(cls("leading-relaxed")),
                        )
                        .child(
                            view()
                                .app_class(cls("text-sm"))
                                .child(bullet("Check your card details"))
                                .child(bullet("Ensure sufficient funds"))
                                .child(bullet("Verify billing address")),
                        ),
                )
                .into_element(),
        ])
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// An alert: `alert().icon(Some(IconName::CircleCheck)).child(alert_title("Saved"))`.
pub fn alert() -> AlertElement;
// AlertElement: .destructive()
/// An alert's title.
pub fn alert_title(title: impl Into<SharedString>) -> AlertTitleElement;
/// An alert's description, under its title.
pub fn alert_description(description: impl Into<SharedString>) -> AlertDescriptionElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Alert, AlertDescription, AlertTitle } from "nsh-shadcn";

export function AlertExample() {
  return (
    <View class="gap-4">
      <Alert icon="circle-check">
        <AlertTitle title="Success! Your changes have been saved" />
        <AlertDescription description="This is an alert with icon, title and description." />
      </Alert>
      <Alert variant="destructive" icon="circle-alert">
        <AlertTitle title="Unable to process your payment." />
        <AlertDescription description="Please verify your billing information and try again." />
      </Alert>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Alert

shadcn's Alert: a bordered callout, an icon beside its title and description. Screen readers hear it as an alert.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "destructive"` | `AlertVariant` | `"default"` | `default` or `destructive`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon at the alert's start, 16 points, beside the title. |
| `children` | `JSX.Element` | `.child(..)` |  | The title and description. |

### AlertTitle

shadcn's AlertTitle: one line, medium weight.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `title` | `string \| null` | `Option<SharedString>` |  | The title, on one line. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the title. |

### AlertDescription

shadcn's AlertDescription: muted text under the title (destructive in a destructive alert).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `description` | `string \| null` | `Option<SharedString>` |  | The description's text (none when empty). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after it: paragraphs (`leading-relaxed`), a list. |

## Where it differs from shadcn/ui in the browser

- `border` is `border border-border` (shadcn's global `* { @apply border-border }`).
- `has-[>svg]:grid-cols-[calc(var(--spacing)*4)_1fr] has-[>svg]:gap-x-3` and `[&>svg]:size-4 [&>svg]:translate-y-0.5 [&>svg]:text-current` style an icon in the alert; NSH has no `:has()` or child selectors, so the `icon` prop places the icon, which takes those classes, and the grid takes `grid-cols-[1rem_1fr] gap-x-3` (NSH has no `calc()`; `--spacing` × 4 is 1rem).
- The destructive variant's `*:data-[slot=alert-description]:text-destructive/90` colors the description; the alert tells its [`AlertDescription`] its variant (a context), which takes `text-destructive/90`.
- `AlertDescription`'s `[&_p]:leading-relaxed` styles the paragraphs in it: a paragraph the app puts in it (a child) takes `leading-relaxed` itself. Its `description` is its own text, as shadcn's text written straight in it, at its line height.
