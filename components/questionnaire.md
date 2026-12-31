# Questionnaire

> A multi-step questionnaire with single-choice, multiple-choice, freeform, and skippable questions. shadcn/ui's Questionnaire for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/questionnaire/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/questionnaire.rs · shadcn/ui: https://ui.shadcn.com/docs/components/questionnaire · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn questionnaire() -> View {
    let saved = signal(SharedString::from("Nothing saved yet"));
    columns(
        column(0.0).child(plan_questions(saved)),
        column(24.0)
            .child(context_question())
            .child(text(move || saved.get()).text_sm().text_color(move || nsh_base::theme().muted_foreground)),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Questions, one at a time: `questionnaire().child(questionnaire_item(..)…)`.
pub fn questionnaire() -> QuestionnaireElement;
/// "Question 1 of 3".
pub fn questionnaire_progress() -> QuestionnaireProgressElement;
/// A question, by its name among the answers: `questionnaire_item("scope")`.
pub fn questionnaire_item(name: impl Into<SharedString>) -> QuestionnaireItemElement;
/// The question's text.
pub fn questionnaire_title(text: impl Into<SharedString>) -> QuestionnaireTitleElement;
/// A line under the question.
pub fn questionnaire_description(text: impl Into<SharedString>) -> QuestionnaireDescriptionElement;
/// The answers of a question.
pub fn questionnaire_choices() -> QuestionnaireChoicesElement;
/// A fixed answer: `questionnaire_choice("tests", "Run the tests")`.
pub fn questionnaire_choice(value: impl Into<SharedString>, label: impl Into<SharedString>) -> QuestionnaireChoiceElement;
/// An answer in the user's own words, named for screen readers.
pub fn questionnaire_input(label: impl Into<SharedString>) -> QuestionnaireInputElement;
/// Why the questionnaire does not go on, while it does not.
pub fn questionnaire_error() -> QuestionnaireErrorElement;
/// The row of the questionnaire's buttons.
pub fn questionnaire_actions() -> QuestionnaireActionsElement;
/// Goes back a question.
pub fn questionnaire_previous() -> QuestionnairePreviousElement;
/// Leaves a question that is not required without an answer.
pub fn questionnaire_skip() -> QuestionnaireSkipElement;
/// Goes on to the next question.
pub fn questionnaire_next() -> QuestionnaireNextElement;
/// Gives the answers, on the last question.
pub fn questionnaire_submit() -> QuestionnaireSubmitElement;
```

Also in Rust:

```rust
/// The `QuestionnaireHandle` of the `super::Questionnaire` around the current view.
pub fn use_questionnaire() -> Option<QuestionnaireHandle>;
impl QuestionnaireHandle {
    /// The active item's place, from 1; 0 without items.
    pub fn current(self) -> usize;
    /// How many items there are, without the disabled ones.
    pub fn total(self) -> usize;
    /// Whether the active item is the last.
    pub fn is_last(self) -> bool;
    /// The active item's name.
    pub fn item(self) -> Option<SharedString>;
    /// Whether the active item has an answer, was skipped, or neither.
    pub fn status(self) -> Option<QuestionnaireStatus>;
    /// Whether the active item cannot be skipped.
    pub fn is_required(self) -> bool;
    /// Shows the item `name`.
    pub fn go_to(self, name: impl Into<SharedString>);
    /// Goes back an item.
    pub fn previous(self);
    /// Goes to the next item once the active one is answered or skipped; else shows its error.
    pub fn next(self);
    /// Leaves the active item without an answer, unless it is required, and goes on: to the next, or submits the last.
    pub fn skip(self);
    /// Gives the answers with `onSubmit` once every item is answered or skipped; else shows the first one that is not, with its error.
    pub fn submit(self);
    /// Next, or submit on the last item.
    pub fn confirm(self);
    /// Takes every answer back to its default, and shows the first item.
    pub fn reset(self);
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import {
  Questionnaire,
  QuestionnaireActions,
  QuestionnaireChoice,
  QuestionnaireChoices,
  QuestionnaireDescription,
  QuestionnaireError,
  QuestionnaireInput,
  QuestionnaireItem,
  QuestionnaireNext,
  QuestionnairePrevious,
  QuestionnaireProgress,
  QuestionnaireSkip,
  QuestionnaireSubmit,
  QuestionnaireTitle,
} from "nsh-shadcn";

export function QuestionnaireExample() {
  const saved = signal("");
  return (
    <View class="max-w-md gap-4">
      <Questionnaire
        shortcuts="letters"
        onSubmit={(e) => saved.set(e.answers.map((a) => `${a.name}: ${a.values.join(", ") || a.status}`).join(" · "))}
      >
        <QuestionnaireProgress />
        <QuestionnaireItem name="direction" required>
          <QuestionnaireTitle text="What should the agent build next?" />
          <QuestionnaireDescription text="Choose a direction or describe another task." />
          <QuestionnaireChoices>
            <QuestionnaireChoice value="tool-calls" label="Tool call timeline" />
            <QuestionnaireChoice value="approvals" label="Approval checkpoints" />
            <QuestionnaireInput accessibilityLabel="Another feature" placeholder="Describe another feature…" />
          </QuestionnaireChoices>
          <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireItem name="signals" multiple>
          <QuestionnaireTitle text="What should every progress update include?" />
          <QuestionnaireChoices>
            <QuestionnaireChoice value="progress" label="Progress" />
            <QuestionnaireChoice value="risks" label="Risks" />
          </QuestionnaireChoices>
          <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireActions>
          <QuestionnairePrevious />
          <QuestionnaireSkip />
          <QuestionnaireNext />
          <QuestionnaireSubmit label="Save plan" />
        </QuestionnaireActions>
      </Questionnaire>
      <Text class="text-sm text-muted-foreground">{saved()}</Text>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Questionnaire

Questions, one at a time.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `item` | `string \| null` | `Option<SharedString>` |  | The active item's name (controlled): the app keeps it and sets the one `onItemChange` asks for. Without it the questionnaire keeps its own, from `defaultItem`. |
| `defaultItem` | `string \| null` | `Option<SharedString>` |  | The item shown at first, while `item` is not set; without it, the first. |
| `items` | `string[]` | `Vec<SharedString>` |  | The items' names in order, for items that come and go; without it, the order they were made in. |
| `shortcuts` | `"none" \| "letters" \| "numbers"` | `QuestionnaireShortcuts` | `"none"` | `letters` or `numbers`: a key per fixed answer, shown on it, that picks it while the focus is in the questionnaire and not in a text. |
| `children` | `JSX.Element` | `.child(..)` |  | A `QuestionnaireProgress`, the `QuestionnaireItem`s, and `QuestionnaireActions`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onItemChange` | `(e: { item: string }) => void` | `.on_item_change(\|item: &SharedString\| ..)` | It shows another item: its name. |
| `onSubmit` | `(e: { answers: QuestionnaireAnswer[] }) => void` | `.on_submit(\|answers: &Vec<QuestionnaireAnswer>\| ..)` | Every item is answered or skipped, and the last was confirmed: the answers, in the items' order. |

### QuestionnaireProgress

Which question of how many shows.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | Its text; without it, "Question 1 of 3". |
| `accessibilityLabel` | `string` | `SharedString` | `"Questionnaire progress".into()` | What screen readers call it. |

### QuestionnaireItem

A question: shown while it is the active one. Its answers stay while others show.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `name` (required) | `string` | `SharedString` |  | Its name among the answers. |
| `required` | `boolean` | `bool` | `false` | It takes an answer: `QuestionnaireSkip` does not show. |
| `multiple` | `boolean` | `bool` | `false` | It takes several of its choices. Read when the item is made. |
| `disabled` | `boolean` | `bool` | `false` | It is left out, of the count too: a question that an earlier answer made pointless. |
| `invalid` | `boolean` | `bool` | `false` | Its answer fails the app's own checks: it shows its error, and the questionnaire does not go on from it. |
| `children` | `JSX.Element` | `.child(..)` |  | A `QuestionnaireTitle`, a `QuestionnaireDescription`, `QuestionnaireChoices` and a `QuestionnaireError`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onStatusChange` | `(e: { status: "unanswered" \| "answered" \| "skipped" }) => void` | `.on_status_change(\|status: &QuestionnaireStatus\| ..)` | It was answered, skipped, or lost its answer. |

### QuestionnaireTitle

The question, which names its item for screen readers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | The question. |

### QuestionnaireDescription

A line under the question.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | How to answer it. |

### QuestionnaireChoices

The answers of an item: one stop of Tab, and the arrows move between them, unless it takes several.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | `QuestionnaireChoice`s, a `QuestionnaireInput`. |

### QuestionnaireChoice

A fixed answer: a radio, or a checkbox in an item that takes several.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` (required) | `string` | `SharedString` |  | Its value among the answers. |
| `label` (required) | `string` | `SharedString` |  | Its text. |
| `description` | `string \| null` | `Option<SharedString>` |  | A line under the label, muted. |
| `defaultChecked` | `boolean` | `bool` | `false` | Chosen at first. Read when the choice is made. |
| `disabled` | `boolean` | `bool` | `false` | It cannot be chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content under the texts. |

### QuestionnaireInput

An answer in the user's own words: the item's answer while it is not empty, in place of a choice unless the item takes several.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call it; a placeholder is not a name. |
| `placeholder` | `string \| null` | `Option<SharedString>` |  | Shown while it is empty. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | Its text at first, which makes it the answer. Read when the input is made. |
| `disabled` | `boolean` | `bool` | `false` | No focus, no editing, half opacity. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onChange` | `(e: { value: string }) => void` | `.on_change(\|value: &SharedString\| ..)` | The user changed the text: the text now. |

### QuestionnaireError

Why the questionnaire does not go on: shown, and said by screen readers, while the item is invalid.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | What is wrong; without it, that an answer is missing. |

### QuestionnaireActions

The row of buttons: back at its start, the others at its end.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | `QuestionnairePrevious`, `QuestionnaireSkip`, `QuestionnaireNext` and `QuestionnaireSubmit`. |

### QuestionnairePrevious

Goes back an item; not there on the first.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text; without it, what it does. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"outline"` | A `crate::Button` variant; shadcn's default is `outline`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | A `crate::Button` size. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |

### QuestionnaireSkip

Leaves the item without an answer; not there on a required one.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text; without it, what it does. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"outline"` | A `crate::Button` variant; shadcn's default is `outline`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | A `crate::Button` size. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |

### QuestionnaireNext

Goes on to the next item, once this one has its answer; not there on the last.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text; without it, what it does. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"default"` | A `crate::Button` variant. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | A `crate::Button` size. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |

### QuestionnaireSubmit

Gives the answers, once every item has its own; there on the last.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text; without it, what it does. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"default"` | A `crate::Button` variant. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | A `crate::Button` size. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** An item's answer, as `Questionnaire`'s `onSubmit` gives it. */
export interface QuestionnaireAnswer {
  /** The item's name. */
  name: string;
```

## Where it differs from shadcn/ui in the browser

- There is no `<form>`: `onSubmit` gives the answers, a [`QuestionnaireAnswer`] per item, in place of a `FormData`, and [`QuestionnaireHandle::reset`] is a form's reset.
- `items`, which shadcn needs to render on a server, is only the names' order, for items that come and go; without it the order is the one they were made in.
- A choice's text is its `label` and `description` props; with a description the label is `font-medium`, as in shadcn's examples. `QuestionnaireChoiceDescription` is that prop.
- The invisible native input over a choice is the choice itself, a radio (or a checkbox in a `multiple` item) of `nsh_base`'s: `data-checked:`, `data-invalid:` and `has-[>input:focus-visible]:` classes are its states. Return on a checked radio confirms the item; on a checkbox it toggles, as Space does, and Command or Control with Return confirms.
- Moving to an item focuses its answer (a text field only when the keyboard moved there, so that no on-screen keyboard comes up), where shadcn focuses the `fieldset`.
- A key that picks another choice of a radio group takes the focus off the group first: only its stop of Tab takes the focus, and that is the focused choice until it has left.
- `[&:not(:has(~[data-slot=questionnaire-description]))]:mb-5` (the legend is outside its fieldset's `gap-5`) is a title that closes the gap when a description follows.
- `min-w-[14ch]` is the `min-w-24` it comes to, `translate-y- [--spacing(0.45)]` `translate-y-[1.8px]`; `min-h-[1lh]` and `selection:text-primary-foreground` are left out.
