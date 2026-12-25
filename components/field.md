# Field

> Combine labels, controls, and help text to compose accessible form fields and grouped inputs. shadcn/ui's Field for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/field/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/field.rs · shadcn/ui: https://ui.shadcn.com/docs/components/field · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn field() -> View {
    columns(
        column()
            .child(section(
                "Input",
                div("w-full max-w-md").child(
                    ui::field_set().child(
                        ui::field_group()
                            .child(
                                ui::field()
                                    .child(ui::field_label("Username"))
                                    .child(ui::input().placeholder(some("Max Leiter")))
                                    .child(ui::field_description(
                                        "Choose a unique username for your account.",
                                    )),
                            )
                            .child(
                                ui::field()
                                    .child(ui::field_label("Password"))
                                    .child(ui::field_description("Must be at least 8 characters long."))
                                    .child(ui::input().placeholder(some("••••••••")).password()),
                            ),
                    ),
                ),
            ))
            .child(section(
                "Switch",
                div("w-full max-w-md").child(
                    ui::field()
                        .orientation(ui::FieldOrientation::Horizontal)
                        .child(
                            ui::field_content()
                                .child(ui::field_label("Multi-factor authentication"))
                                .child(ui::field_description(
                                    "Enable multi-factor authentication. If you do not have a two-factor device, you can use a one-time code sent to your email.",
                                )),
                        )
                        .child(ui::switch().accessibility_label(some("MFA"))),
                ),
            )),
        column()
            .child(section(
                "Choice card",
                div("w-full max-w-md").child(
                    ui::field_group().child(
                        ui::field_set()
                            .child(ui::field_label("Compute Environment"))
                            .child(ui::field_description(
                                "Select the compute environment for your cluster.",
                            ))
                            .child(
                                ui::radio_group()
                                    .default_value(some("kubernetes"))
                                    .child(choice_card(
                                        "kubernetes",
                                        "Kubernetes",
                                        "Run GPU workloads on a K8s configured cluster.",
                                    ))
                                    .child(choice_card(
                                        "vm",
                                        "Virtual Machine",
                                        "Access a VM configured cluster to run GPU workloads.",
                                    )),
                            ),
                    ),
                ),
            ))
            .child(section(
                "Checkbox and error",
                div("w-full max-w-md").child(
                    ui::field_group()
                        .child(
                            ui::field()
                                .orientation(ui::FieldOrientation::Horizontal)
                                .child(ui::checkbox().default_checked(true).accessibility_label(some("Same as shipping")))
                                .child(
                                    ui::field_label("Same as shipping address")
                                        .app_class(some("font-normal")),
                                ),
                        )
                        .child(
                            ui::field()
                                .invalid(true)
                                .child(ui::field_label("Email"))
                                .child(ui::input().default_value(some("max@")).invalid(true))
                                .child(ui::field_error(["Enter a valid email address."])),
                        ),
                ),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A set of fields with a legend.
pub fn field_set() -> FieldSetElement;
/// The title of a `field_set`.
pub fn field_legend(label: impl Into<SharedString>) -> FieldLegendElement;
/// A column of fields.
pub fn field_group() -> FieldGroupElement;
/// A field: a label, its control, a description, an error.
pub fn field() -> FieldElement;
/// The label and description beside a control in a horizontal `field`.
pub fn field_content() -> FieldContentElement;
/// The label of a field's control; pressing it activates the control.
pub fn field_label(label: impl Into<SharedString>) -> FieldLabelElement;
/// A label's look for a part that labels nothing (a choice card's title).
pub fn field_title(label: impl Into<SharedString>) -> FieldTitleElement;
/// Help text for a field.
pub fn field_description(label: impl Into<SharedString>) -> FieldDescriptionElement;
/// A line between groups of fields.
pub fn field_separator() -> FieldSeparatorElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, Input, Switch } from "nsh-shadcn";

export function FieldExample() {
  const password = signal("");
  const short = () => password() !== "" && password().length < 8;
  return (
    <FieldGroup>
      <Field invalid={short()}>
        <FieldLabel label="Password" />
        <Input
          type="password"
          value={password()}
          invalid={short()}
          onChange={(e) => password.set(e.value)}
          accessibilityLabel="Password"
        />
        <FieldDescription label="Must be at least 8 characters long." />
        <If when={short()}>
          <FieldError errors={["The password is too short."]} />
        </If>
      </Field>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel label="Multi-factor authentication" />
          <FieldDescription label="Asks for a code when you sign in." />
        </FieldContent>
        <Switch defaultChecked accessibilityLabel="Multi-factor authentication" />
      </Field>
    </FieldGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### FieldSet

shadcn's FieldSet: a `<fieldset>`, `flex flex-col gap-6`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The legend, description and fields. |

### FieldLegend

shadcn's FieldLegend: the title of a `FieldSet`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The legend's text. |
| `variant` | `"legend" \| "label"` | `FieldLegendVariant` | `"legend"` | `legend` or `label`. |

### FieldGroup

shadcn's FieldGroup: a column of fields, `gap-7`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The fields. |

### Field

shadcn's Field: a label, its control, a description and an error.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"vertical" \| "horizontal" \| "responsive"` | `FieldOrientation` | `"vertical"` | `vertical`, `horizontal` or `responsive`. |
| `invalid` | `boolean` | `bool` | `false` | Its value fails the app's checks: its text turns destructive (shadcn's `data-invalid`). |
| `disabled` | `boolean` | `bool` | `false` | Its label and title dim (shadcn's `data-disabled`); disable the control too. |
| `children` | `JSX.Element` | `.child(..)` |  | The label, control, description, error. |

### FieldContent

shadcn's FieldContent: the label and description beside a control.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | A label (or title) and its description. |

### FieldLabel

shadcn's FieldLabel: a `Label` for its field's control. A press on it activates the control.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The label's text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text: a `Field` makes it a choice card. |

### FieldTitle

shadcn's FieldTitle: a label's look on a part that labels nothing (a choice card's title).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The title's text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text. |

### FieldDescription

shadcn's FieldDescription: help text under a label or a control.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The description's text. |
| `children` | `JSX.Element` | `.child(..)` |  | Spans after the text, in its paragraph: a link (shadcn's `<a>`, drawn with `[&>a]`'s `underline underline-offset-4`). |

### FieldSeparator

shadcn's FieldSeparator: a line between groups of fields, with an optional label on it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Text on the line ("Or continue with"). |

### FieldError

shadcn's FieldError: what is wrong with the field's value.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `errors` | `string[]` | `Vec<SharedString>` |  | The error messages: one is shown as it is, several as a list, the same message once. None: nothing is shown. |

## Where it differs from shadcn/ui in the browser

- `data-[invalid=true]:` / `data-[disabled=true]:` are the `invalid` / `disabled` props of [`Field`]; its parts read them (`group-data-[disabled=true]/field:opacity-50`).
- Field's `[&>*]:w-full` (vertical): a column stretches its children in NSH as it does; the label, `w-fit` otherwise, is `w-full` there.
- Field's `[&>[data-slot=field-label]]:flex-auto` (horizontal): the label's own `flex-auto`. `has-[>[data-slot=field-content]]:items-start` follows a [`FieldContent`] inside it, and the checkbox's or radio's `mt-px` beside one is theirs.
- `responsive` turns horizontal at the field group's `@md` width (`@container/field-group`, `@md/field-group:`), as shadcn's; the label's `flex-auto` and the control's `mt-px` follow `horizontal` only.
- FieldLabel's `has-[>[data-slot=field]]:…` (a choice card: a label around a Field) applies when a [`Field`] is inside it, and `has-data-[state=checked]:…` while that field's control is checked; the inner field's `[&>*]:data-[slot=field]:p-4` is its own `p-4`.
- FieldDescription's `last:mt-0 nth-last-2:-mt-1`: `-mt-1 last:mt-0` (NSH has `last:` but no `nth-last-*`), so a description before the last two children of its parent pulls up too; `[[data-variant=legend]+&]:-mt-1.5` applies in a [`FieldSet`] whose legend is a `legend`.
- FieldSet's `has-[>[data-slot=radio-group]]:gap-3` follows a radio group placed in it; FieldGroup's `[&>[data-slot=field-group]]:gap-4` is a nested group's own.
- FieldLegend: a `<legend>` is laid out by the browser outside its fieldset's flex gap; here it is a flex item, so its `mb-3` less the set's gap is a negative margin.
- FieldSeparator: `-my-2 h-5`, the line `absolute inset-0 top-1/2`, as shadcn's; the line is `separator.tsx`'s `bg-border h-px w-full`.
- FieldError's list (`list-disc`, unknown to NSH) draws its bullets as text.
- `text-balance` is left out. `[&>a]:…` (a link in a description) are the classes of [`FIELD_DESCRIPTION_LINK`], which the app gives the link it puts in the description (a span of its text).
