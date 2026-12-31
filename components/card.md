# Card

> Displays a card with header, content, and footer. shadcn/ui's Card for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/card/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/card.rs · shadcn/ui: https://ui.shadcn.com/docs/components/card · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn card() -> View {
    let field =
        |name: &'static str, input: AnyElement| view().gap_2().child(ui::label(name)).child(input);
    view().child(
        ui::card()
            .app_class(cls("w-full max-w-sm"))
            .child(
                ui::card_header()
                    .child(ui::card_title("Login to your account"))
                    .child(ui::card_description(
                        "Enter your email below to login to your account",
                    ))
                    .action(ui::card_action().child(ui::button("Sign Up").link())),
            )
            .child(
                ui::card_content().child(
                    view()
                        .gap_6()
                        .child(field(
                            "Email",
                            input().placeholder("m@example.com").app_class(cls(INPUT)).into_element(),
                        ))
                        .child(
                            view()
                                .gap_2()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .child(ui::label("Password"))
                                        .child(
                                            nsh_base::link()
                                                .href("#")
                                                .app_class(cls(
                                                    "ml-auto inline-block text-sm underline-offset-4 hover:underline",
                                                ))
                                                .child(text("Forgot your password?")),
                                        ),
                                )
                                .child(input().masked(true).label("Password").app_class(cls(INPUT))),
                        ),
                ),
            )
            .child(
                ui::card_footer()
                    .app_class(cls("flex-col gap-2"))
                    .child(ui::button("Login").app_class(cls("w-full")))
                    .child(ui::button("Login with Google").outline().app_class(cls("w-full"))),
            ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A card: `card().child(card_header()..).child(card_content()..)`.
pub fn card() -> CardElement;
/// A card's header: its title and description, and an `.action(..)` at its top right.
pub fn card_header() -> CardHeaderElement;
/// A card's title.
pub fn card_title(title: impl Into<SharedString>) -> CardTitleElement;
/// A card's description, under its title.
pub fn card_description(description: impl Into<SharedString>) -> CardDescriptionElement;
/// What a card's header holds at its top right: `card_header().action(card_action().child(..))`.
pub fn card_action() -> CardActionElement;
/// A card's body.
pub fn card_content() -> CardContentElement;
/// A card's footer.
pub fn card_footer() -> CardFooterElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text } from "nsh";
import { Button, Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "nsh-shadcn";

export function CardExample() {
  return (
    <Card class="w-full max-w-sm">
      <CardHeader
        action={
          <CardAction>
            <Button label="Sign up" variant="link" />
          </CardAction>
        }
      >
        <CardTitle title="Login to your account" />
        <CardDescription description="Enter your email below to login to your account" />
      </CardHeader>
      <CardContent>
        <Text class="text-sm">The card's body.</Text>
      </CardContent>
      <CardFooter>
        <Button label="Login" class="w-full" />
      </CardFooter>
    </Card>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Card

shadcn's Card: a bordered surface holding a header, content and a footer.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### CardHeader

shadcn's CardHeader: the title and description, in a grid with the action beside them.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `action` | `JSX.Element` | `Option<Slot>` |  | A `CardAction` at the header's top right, beside the title and description (shadcn's `CardAction` child). |
| `children` | `JSX.Element` | `.child(..)` |  | The title and description. |

### CardTitle

shadcn's CardTitle.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `title` | `string \| null` | `Option<SharedString>` |  | The title. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the title. |

### CardDescription

shadcn's CardDescription: muted text under the title.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `description` | `string \| null` | `Option<SharedString>` |  | The description. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the description. |

### CardAction

shadcn's CardAction: what the header holds at its top right (a button, a link). Give it to `CardHeader`'s `action`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### CardContent

shadcn's CardContent: the card's body.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### CardFooter

shadcn's CardFooter: a row under the content.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

## Where it differs from shadcn/ui in the browser

- `border` is `border border-border` (shadcn's global `* { @apply border-border }`; NSH has no global rules).
- `has-data-[slot=card-action]:grid-cols-[1fr_auto]` follows the header's `action` slot: NSH has no `:has()`, so the action is a prop of the header, which takes the second column while it holds one.
- `Card` adds `text-base`: shadcn's card text with no size of its own (the title) inherits the page's 16px / 1.5; NSH's default text is 14 points.
- `[.border-b]:pb-6` (header) and `[.border-t]:pt-6` (footer) pad a header or footer the app gave a border; NSH cannot select on the app's classes, so an app adding `border-b` adds `pb-6` with it.
