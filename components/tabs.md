# Tabs

> A set of layered sections of content—known as tab panels—that are displayed one at a time. shadcn/ui's Tabs for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/tabs/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/tabs.rs · shadcn/ui: https://ui.shadcn.com/docs/components/tabs · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn tabs_page() -> View {
    let account = card()
        .child(card_header(
            "Account",
            "Make changes to your account here. Click save when you're done.",
        ))
        .child(
            div("grid gap-6 px-6")
                .child(field("Name", "Pedro Duarte", false))
                .child(field("Username", "@peduarte", false)),
        )
        .child(div("flex items-center px-6").child(ui::button("Save changes")));
    let password = card()
        .child(card_header(
            "Password",
            "Change your password here. After saving, you'll be logged out.",
        ))
        .child(
            div("grid gap-6 px-6")
                .child(field("Current password", "", true))
                .child(field("New password", "", true)),
        )
        .child(div("flex items-center px-6").child(ui::button("Save password")));
    view()
        .flex_row()
        .items_start()
        .gap_8()
        .child(
            div("flex w-full max-w-sm flex-col gap-6").child(
                ui::tabs("account")
                    .child(
                        ui::tabs_list()
                            .child(ui::tabs_trigger("account", "Account"))
                            .child(ui::tabs_trigger("password", "Password")),
                    )
                    .child(ui::tabs_content("account").child(account))
                    .child(ui::tabs_content("password").child(password)),
            ),
        )
        .child(
            view()
                .gap_8()
                .child(example(
                    "Line",
                    ui::tabs("overview").child(
                        ui::tabs_list()
                            .line()
                            .child(ui::tabs_trigger("overview", "Overview"))
                            .child(ui::tabs_trigger("analytics", "Analytics"))
                            .child(ui::tabs_trigger("reports", "Reports")),
                    ),
                ))
                .child(example(
                    "Vertical",
                    ui::tabs("general").vertical().child(
                        ui::tabs_list()
                            .child(ui::tabs_trigger("general", "General"))
                            .child(ui::tabs_trigger("security", "Security"))
                            .child(ui::tabs_trigger("billing", "Billing").disabled(true)),
                    ),
                )),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Tabs, `default_value` selected at first: `tabs("account").child(tabs_list()..)`.
pub fn tabs(default_value: impl Into<SharedString>) -> TabsElement;
// TabsElement: .vertical()
/// The list of a `Tabs`' triggers.
pub fn tabs_list() -> TabsListElement;
// TabsListElement: .line()
/// A tab of a `TabsList`: `tabs_trigger("account", "Account")`.
pub fn tabs_trigger(value: impl Into<SharedString>, label: impl Into<SharedString>) -> TabsTriggerElement;
/// What shows while the tab of `value` is selected.
pub fn tabs_content(value: impl Into<SharedString>) -> TabsContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text } from "nsh";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "nsh-shadcn";

export function TabsExample() {
  const tab = signal("account");
  return (
    <Tabs value={tab()} onValueChange={(e) => tab.set(e.value)} class="w-[400px]">
      <TabsList>
        <TabsTrigger value="account" label="Account" />
        <TabsTrigger value="password" label="Password" />
      </TabsList>
      <TabsContent value="account">
        <Text class="text-sm">Make changes to your account here.</Text>
      </TabsContent>
      <TabsContent value="password">
        <Text class="text-sm">Change your password here.</Text>
      </TabsContent>
    </Tabs>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Tabs

shadcn's Tabs: a `TabsList` of `TabsTrigger`s and the `TabsContent` of the selected one.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string \| null` | `Option<SharedString>` |  | The selected tab's `value`, held by the app; without it the tabs keep their own, from `defaultValue`. |
| `defaultValue` | `string` | `SharedString` |  | The tab selected at first, while `value` is not set. |
| `orientation` | `"horizontal" \| "vertical"` | `TabsOrientation` | `"horizontal"` | `horizontal` (the list over the content) or `vertical` (beside it). |
| `children` | `JSX.Element` | `.child(..)` |  | The `TabsList` and the `TabsContent`s. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onValueChange` | `(e: { value: string }) => void` | `.on_value_change(\|value: &SharedString\| ..)` | A tab was selected: its `value`. |

### TabsList

shadcn's TabsList: the row (or column) of tabs; its arrow keys move between them (`nsh_base::Tabs`).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "line"` | `TabsListVariant` | `"default"` | `default` (a muted track) or `line` (an underline). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the list. |
| `children` | `JSX.Element` | `.child(..)` |  | The `TabsTrigger`s. |

### TabsTrigger

shadcn's TabsTrigger: a tab of the list; a press selects it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string` | `SharedString` |  | The tab's value: the `TabsContent` of the same value shows while it is selected. |
| `label` | `string \| null` | `Option<SharedString>` |  | Its text. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the text. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say, when there is no label. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

### TabsContent

shadcn's TabsContent: shown while its tab is selected.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string` | `SharedString` |  | The value of the tab it belongs to. |
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

## Where it differs from shadcn/ui in the browser

- `group-data-[orientation=…]/tabs:` and `group-data-[variant=…]/tabs-list:` read the root's orientation and the list's variant; the component knows both, so it picks the classes of the one it has.
- `data-[state=active]:` is `selected:` (the tab's selected state).
- `after:` draws the line variant's underline; NSH has no pseudo-elements, so the underline is a child of the trigger with the `after:` classes, shown by `group-selected:opacity-100`.
- In the line variant, `group-data-[variant=line]/tabs-list:data-[state=active]:bg-transparent` wins over `data-[state=active]:bg-background` in CSS by its specificity; here the line variant's classes come after the others, so they win by their place.
- `[&_svg]:…` sizes the `icon` prop's icon (`size-4`).
- `h-[calc(100%-1px)]` (NSH has no `calc()` in lengths) is `h-[29px]` in a row, the list's 36 points less its padding and the point; in a column, where the list fits its tabs, the tab's own height.
- `flex-1` is `flex-auto`: in a list that fits its tabs (`w-fit`) a browser resolves `flex-1`'s `0%` basis as the tab's content, so each tab keeps its width; NSH's `flex-1` would make them equal.
- `focus-visible:outline-1 focus-visible:outline-ring`: NSH draws an outline as CSS does.
