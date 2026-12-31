# Field

> Combine labels, controls, and help text to compose accessible form fields and grouped inputs. shadcn/ui's Field for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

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

fn validated_form() -> View {
    let form = ui::use_form(SignUp::default())
        .validate_on(ui::ValidateOn::Blur)
        .rule("email", |v| validate::required(&v.email, "Enter your email."))
        .rule("email", |v| validate::email(&v.email, "Enter a valid email address."))
        .rule("password", |v| validate::required(&v.password, "Choose a password."))
        .rule("password", |v| validate::min_length(&v.password, 8, "Use at least 8 characters."))
        .rule("repeat", |v| (v.repeat != v.password).then(|| "The passwords differ.".into()));
    let welcome = signal(None::<SharedString>);
    let text_field = move |name: &'static str,
                           title: &'static str,
                           value: fn(&mut SignUp) -> &mut SharedString| {
        ui::field()
            .invalid(move || form.invalid(name))
            .child(ui::field_label(title))
            .child(
                ui::input()
                    .r#type(if name == "email" { ui::InputType::Email } else { ui::InputType::Password })
                    .value(move || Some(form.with(|v| value(&mut v.clone()).clone())))
                    .invalid(move || form.invalid(name))
                    .accessibility_label(some(title))
                    .on_change(move |text: &SharedString| form.set(name, |v| *value(v) = text.clone()))
                    .on_blur(move || form.blur(name)),
            )
            .child(form.field_error(name))
    };
    div("w-full max-w-md").child(section(
        "Validation",
        div("flex flex-col").child(
            ui::field_group()
                .child(text_field("email", "Email", |v| &mut v.email))
                .child(text_field("password", "Password", |v| &mut v.password))
                .child(text_field("repeat", "Repeat password", |v| &mut v.repeat))
                .child(
                    ui::field()
                        .orientation(ui::FieldOrientation::Horizontal)
                        .child(ui::button("Sign up").on_press(move || {
                            form.submit(|v| welcome.set(Some(format!("Welcome, {}.", v.email).into())));
                        }))
                        .child(ui::button("Reset").outline().on_press(move || {
                            form.reset();
                            welcome.set(None);
                        })),
                )
                .child(dynamic(move || welcome.get().map(ui::field_description))),
        ),
    ))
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

Also in Rust:

```rust
/// A form starting at `initial`; call it in a component, as `signal`.
pub fn use_form<T: Clone + PartialEq + 'static>(initial: T) -> Form<T>;
/// Something other than white space.
pub fn required(value: &str, message: impl Into<SharedString>) -> Option<SharedString>;
/// At least `length` characters.
pub fn min_length(value: &str, length: usize, message: impl Into<SharedString>) -> Option<SharedString>;
/// At most `length` characters.
pub fn max_length(value: &str, length: usize, message: impl Into<SharedString>) -> Option<SharedString>;
/// An email address: the ones HTML's `type="email"` takes whose domain has a dot (`max@example.com`).
pub fn email(value: &str, message: impl Into<SharedString>) -> Option<SharedString>;
impl Form {
    /// Checks `field` with `rule`: what is wrong, if something is. A field takes any number of rules and shows the errors of all.
    pub fn rule(self, field: &'static str, rule: impl Fn(&T) -> Option<SharedString> + 'static) -> Self;
    /// When a field is first checked (`ValidateOn::Submit` without it).
    pub fn validate_on(self, when: ValidateOn) -> Self;
    /// Reads the values, and follows them: `form.with(|v| v.email.clone())`.
    pub fn with<R>(self, read: impl FnOnce(&T) -> R) -> R;
    /// Changes the value of `field`: `form.set("email", |v| v.email = text)`. An error the app gave it with `set_error` goes.
    pub fn set(self, field: &'static str, change: impl FnOnce(&mut T));
    /// `field` lost the focus: an input's `on_blur`.
    pub fn blur(self, field: &'static str);
    /// The `FieldError` of `field`, mounted while `errors` has something to say.
    pub fn field_error(self, field: &'static str) -> impl IntoElement;
    /// What is wrong with `field`, for its `FieldError`; nothing until it is checked.
    pub fn errors(self, field: &str) -> Vec<SharedString>;
    /// Whether `errors` has any, for the `invalid` of the field and its control.
    pub fn invalid(self, field: &str) -> bool;
    /// Whether every rule holds, shown or not: for a submit button that is disabled until then.
    pub fn is_valid(self) -> bool;
    /// Gives `field` an error no rule can find (the server's "This email is taken."), until its value changes.
    pub fn set_error(self, field: &'static str, error: impl Into<SharedString>);
    /// Checks every field, and calls `save` with the values when every rule holds; otherwise the fields show their errors. Whether it called it.
    pub fn submit(self, save: impl FnOnce(&T)) -> bool;
    /// The first field with an error, in the order of the rules: the one to focus after a `submit` that failed.
    pub fn first_invalid(self) -> Option<&'static str>;
    /// The initial values, and no field checked.
    pub fn reset(self);
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import {
  Button,
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  Input,
  Switch,
  validate,
} from "nsh-shadcn";

export function FieldExample() {
  const password = signal("");
  const checked = signal(false);
  const errors = () =>
    checked()
      ? validate(password(), {
          required: "Choose a password.",
          minLength: { length: 8, message: "Use at least 8 characters." },
        })
      : [];
  return (
    <FieldGroup>
      <Field invalid={errors().length > 0}>
        <FieldLabel label="Password" />
        <Input
          type="password"
          value={password()}
          invalid={errors().length > 0}
          onChange={(e) => password.set(e.value)}
          accessibilityLabel="Password"
        />
        <FieldDescription label="Must be at least 8 characters long." />
        <If when={errors().length > 0}>
          <FieldError errors={errors()} />
        </If>
      </Field>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel label="Multi-factor authentication" />
          <FieldDescription label="Asks for a code when you sign in." />
        </FieldContent>
        <Switch defaultChecked accessibilityLabel="Multi-factor authentication" />
      </Field>
      <Button label="Save" class="self-start" onPress={() => checked.set(true)} />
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
| `labelClass` | `string \| null` | `Option<SharedString>` |  | The classes of the text, after its own (shadcn's `*:data-[slot=field-separator-content]:…`): `bg-card` in a card. |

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
