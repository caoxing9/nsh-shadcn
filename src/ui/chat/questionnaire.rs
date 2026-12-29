//! [`Questionnaire`] and its parts, after shadcn/ui's `questionnaire.tsx`:
//! questions one at a time, with fixed answers, an answer of the user's own,
//! several answers, and questions that can be skipped: an agent asking what
//! it needs to know, an onboarding, a survey.
//!
//! new-york-v4 does not have it (see [`super::Trace`]): this is
//! `bases/radix/ui/questionnaire.tsx` with the classes of `style-vega.css`,
//! word for word, and the behavior of `@shadcn/react`'s `Questionnaire`,
//! which is headless: an item is answered or skipped before the next one
//! shows, the last submits, the first that is neither shows its error.
//! What differs:
//!
//! - There is no `<form>`: `onSubmit` gives the answers, a
//!   [`QuestionnaireAnswer`] per item, in place of a `FormData`, and
//!   [`QuestionnaireHandle::reset`] is a form's reset.
//! - `items`, which shadcn needs to render on a server, is only the names'
//!   order, for items that come and go; without it the order is the one
//!   they were made in.
//! - A choice's text is its `label` and `description` props; with a
//!   description the label is `font-medium`, as in shadcn's examples.
//!   `QuestionnaireChoiceDescription` is that prop.
//! - The invisible native input over a choice is the choice itself, a radio
//!   (or a checkbox in a `multiple` item) of `nsh_base`'s: `data-checked:`,
//!   `data-invalid:` and `has-[>input:focus-visible]:` classes are its
//!   states. Return on a checked radio confirms the item; on a checkbox it
//!   toggles, as Space does, and Command or Control with Return confirms.
//! - Moving to an item focuses its answer (a text field only when the
//!   keyboard moved there, so that no on-screen keyboard comes up), where
//!   shadcn focuses the `fieldset`.
//! - A key that picks another choice of a radio group takes the focus off
//!   the group first: only its stop of Tab takes the focus, and that is the
//!   focused choice until it has left.
//! - `[&:not(:has(~[data-slot=questionnaire-description]))]:mb-5` (the
//!   legend is outside its fieldset's `gap-5`) is a title that closes the
//!   gap when a description follows.
//! - `min-w-[14ch]` is the `min-w-24` it comes to, `translate-y-
//!   [--spacing(0.45)]` `translate-y-[1.8px]`; `min-h-[1lh]` and
//!   `selection:text-primary-foreground` are left out.

mod state;

use std::sync::Arc;

use nsh_core::prelude::*;
use nsh_core::{AccessibilityValue, KeyEvent};

use self::state::{Answer, AnswerKind, Item, new_id, shortcut_at, shortcut_index};
pub use self::state::{QuestionnaireHandle, use_questionnaire};
use super::message::Counter;
use crate::cn::cn;
use crate::icon::{IconName, icon};
use crate::ui::button::{ButtonSize, ButtonVariant, button};

/// The keys that pick an answer: shadcn's `shortcuts`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum QuestionnaireShortcuts {
    /// None.
    #[default]
    None,
    /// `A`, `B`, `C`, …
    Letters,
    /// `1`, `2`, `3`, …
    Numbers,
}

/// Whether an item has its answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum QuestionnaireStatus {
    /// Not yet.
    #[default]
    Unanswered,
    /// It has.
    Answered,
    /// Left without one, on purpose.
    Skipped,
}

/// An item's answer, as [`Questionnaire`]'s `onSubmit` gives it.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct QuestionnaireAnswer {
    /// The item's name.
    pub name: SharedString,
    /// The values of the chosen answers, a text of the user's own among
    /// them; none when it was skipped.
    pub values: Vec<SharedString>,
    /// `answered` or `skipped`.
    pub status: QuestionnaireStatus,
}

const QUESTIONNAIRE: &str = "flex w-full min-w-0 flex-col gap-6";

const PROGRESS: &str = "w-fit min-w-24 text-xs font-medium text-muted-foreground tabular-nums";

const ITEM: &str = "flex min-w-0 flex-col gap-5 outline-none";

const TITLE: &str = "text-base font-semibold text-pretty";

const TITLE_OVER_DESCRIPTION: &str = "-mb-5";

const DESCRIPTION: &str = "text-sm text-pretty text-muted-foreground";

const CHOICES: &str = "flex min-w-0 flex-col gap-3";

const CHOICE: &str = "relative flex min-h-11 cursor-pointer flex-row items-start gap-3 rounded-md border \
    border-input bg-transparent px-4 py-3.5 text-start text-sm shadow-xs transition-colors outline-none \
    select-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 \
    disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 dark:bg-input/20";

const CHOICE_UNCHECKED: &str = "hover:bg-muted/50";

const CHOICE_CHECKED: &str = "border-primary/40 bg-muted dark:bg-muted";

const CHOICE_INVALID: &str = "border-destructive";

const INDICATOR: &str = "pointer-events-none relative flex size-4 shrink-0 items-center justify-center border \
    border-input dark:bg-input/30";

const INDICATOR_CHECKED: &str = "border-primary bg-primary text-primary-foreground dark:bg-primary";

const DOT: &str = "size-2 rounded-full bg-primary-foreground";

const CHECK: &str = "size-3.5";

const LABEL: &str = "flex min-w-0 flex-1 flex-col gap-1 leading-snug";

const SHORTCUT: &str = "pointer-events-none ms-auto inline-flex size-5 shrink-0 items-center justify-center \
    rounded-md border border-input bg-background font-mono text-[0.625rem] leading-none font-medium \
    text-muted-foreground shadow-xs";

const BESIDE_LABEL: &str = "translate-y-[1.8px]";

const BESIDE_DESCRIBED_LABEL: &str = "translate-y-0.5";

const INPUT: &str = "h-9 min-h-11 w-full min-w-0 rounded-md border border-input bg-transparent px-2.5 py-1 \
    text-base shadow-xs transition outline-none selection:bg-primary placeholder:text-muted-foreground \
    focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none \
    disabled:cursor-not-allowed disabled:opacity-50 sm:min-h-0 md:text-sm dark:bg-input/30";

const INPUT_INVALID: &str = "border-destructive ring-3 ring-destructive/20 dark:border-destructive/50 \
    dark:ring-destructive/40";

const ERROR: &str = "text-sm text-destructive";

const ACTIONS: &str = "grid min-h-11 w-full grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-2 sm:min-h-9";

const PREVIOUS: &str = "col-start-1 row-start-1 min-h-11 justify-self-start sm:min-h-0";

const SKIP: &str = "col-start-2 row-start-1 min-h-11 justify-self-end sm:min-h-0";

const FORWARD: &str = "col-start-3 row-start-1 min-h-11 justify-self-end sm:min-h-0";

fn choice_classes(checked: bool, invalid: bool) -> SharedString {
    cn([
        CHOICE,
        if checked { CHOICE_CHECKED } else { CHOICE_UNCHECKED },
        if invalid { CHOICE_INVALID } else { "" },
    ])
}

fn indicator_classes(multiple: bool, checked: bool, described: bool) -> SharedString {
    cn([
        INDICATOR,
        if multiple { "rounded-[4px]" } else { "rounded-full" },
        if checked { INDICATOR_CHECKED } else { "" },
        beside(described),
    ])
}

fn beside(described: bool) -> &'static str {
    if described { BESIDE_DESCRIBED_LABEL } else { BESIDE_LABEL }
}

/// The props of [`Questionnaire`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireProps {
    /// The active item's name (controlled): the app keeps it and sets the
    /// one `onItemChange` asks for. Without it the questionnaire keeps its
    /// own, from `defaultItem`.
    pub item: Prop<Option<SharedString>>,
    /// The item shown at first, while `item` is not set; without it, the
    /// first.
    pub default_item: Prop<Option<SharedString>>,
    /// The items' names in order, for items that come and go; without it,
    /// the order they were made in.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// `letters` or `numbers`: a key per fixed answer, shown on it, that
    /// picks it while the focus is in the questionnaire and not in a text.
    #[prop(default)]
    pub shortcuts: Prop<QuestionnaireShortcuts>,
    /// A [`QuestionnaireProgress`], the [`QuestionnaireItem`]s, and
    /// [`QuestionnaireActions`].
    pub children: Prop<Children>,
}

/// The events of a [`Questionnaire`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionnaireEvent {
    /// It shows another item: its name.
    #[args(item)]
    ItemChange(SharedString),
    /// Every item is answered or skipped, and the last was confirmed: the
    /// answers, in the items' order.
    #[args(answers)]
    Submit(Vec<QuestionnaireAnswer>),
}

/// Questions, one at a time.
#[component]
pub fn Questionnaire(props: QuestionnaireProps, cx: Scope<QuestionnaireEvent>) -> impl IntoElement {
    let default_item = props.default_item.get_untracked();
    let handle = QuestionnaireHandle {
        items: signal(Vec::new()),
        order: props.items,
        controlled: props.item,
        own: signal(default_item.clone()),
        default_item: stored(default_item),
        shortcuts: props.shortcuts,
        focused: signal(None),
        focus_after_blur: stored(None),
        emit: cx,
    };
    provide_context(handle);
    view()
        .app_class(Some(SharedString::from(QUESTIONNAIRE)))
        .on_key_down(move |event: &KeyEvent| answer_key(handle, event))
        .child(props.children)
}

fn answer_key(handle: QuestionnaireHandle, event: &KeyEvent) {
    if event.repeat {
        return;
    }
    let Some(item) = untracked(|| handle.active()) else {
        return;
    };
    let answers = item.answers.get_untracked();
    let focused = handle.focused.get_untracked();
    let focused = answers.iter().find(|answer| Some(answer.id) == focused);
    let in_text = focused.is_some_and(|answer| answer.kind == AnswerKind::Input);
    let on_radio = focused.is_some_and(|answer| answer.kind == AnswerKind::Choice) && !item.multiple;
    let held = event.modifiers;
    let key = event.key.as_ref();
    if key == "Enter" && (held.cmd || held.ctrl) && !held.alt && !held.shift {
        handle.confirm();
        return;
    }
    if held.cmd || held.ctrl || held.alt || in_text {
        return;
    }
    match key {
        "Enter" if on_radio && focused.is_some_and(|a| untracked(|| item.is_selected(a.id))) => handle.confirm(),
        "ArrowLeft" if !on_radio => handle.previous(),
        "ArrowRight" if !on_radio && untracked(|| item.status()) != QuestionnaireStatus::Unanswered => handle.next(),
        _ => {
            let pressed = shortcut_index(handle.shortcuts.get_untracked(), key)
                .and_then(|index| untracked(|| item.choices()).get(index).copied());
            if let Some(answer) = pressed {
                let on = !item.multiple || !untracked(|| item.is_selected(answer.id));
                item.select(answer.id, on);
                handle.move_focus(item, answer);
            }
        }
    }
}

/// The props of [`QuestionnaireProgress`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireProgressProps {
    /// Its text; without it, "Question 1 of 3".
    pub text: Prop<Option<SharedString>>,
    /// What screen readers call it.
    #[prop(default = "Questionnaire progress".into())]
    pub accessibility_label: Prop<SharedString>,
}

/// Which question of how many shows.
#[component]
pub fn QuestionnaireProgress(props: QuestionnaireProgressProps) -> impl IntoElement {
    let handle = use_questionnaire();
    let place = move || handle.map_or((0, 0), |handle| (handle.current(), handle.total()));
    let words = move || {
        props.text.get().unwrap_or_else(|| {
            let (current, total) = place();
            SharedString::from(if total == 0 { String::new() } else { format!("Question {current} of {total}") })
        })
    };
    view()
        .app_class(Some(SharedString::from(PROGRESS)))
        .role(AccessibilityRole::Progressbar)
        .label(move || props.accessibility_label.get())
        .accessibility_value(move || {
            let (current, total) = place();
            (total > 0).then(|| AccessibilityValue {
                min: Some(1.0),
                max: Some(total as f32),
                now: Some(current as f32),
                text: Some(Arc::from(words().as_ref())),
                ..AccessibilityValue::default()
            })
        })
        .child(text(words))
}

#[derive(Clone, Copy)]
struct ItemContext {
    item: Item,
    title: Signal<SharedString>,
    descriptions: Counter,
}

/// The props of [`QuestionnaireItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireItemProps {
    /// Its name among the answers.
    pub name: Prop<SharedString>,
    /// It takes an answer: [`QuestionnaireSkip`] does not show.
    #[prop(default)]
    pub required: Prop<bool>,
    /// It takes several of its choices. Read when the item is made.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// It is left out, of the count too: a question that an earlier answer
    /// made pointless.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its answer fails the app's own checks: it shows its error, and the
    /// questionnaire does not go on from it.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// A [`QuestionnaireTitle`], a [`QuestionnaireDescription`],
    /// [`QuestionnaireChoices`] and a [`QuestionnaireError`].
    pub children: Prop<Children>,
}

/// The events of a [`QuestionnaireItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionnaireItemEvent {
    /// It was answered, skipped, or lost its answer.
    #[args(status)]
    StatusChange(QuestionnaireStatus),
}

/// A question: shown while it is the active one. Its answers stay while
/// others show.
#[component]
pub fn QuestionnaireItem(props: QuestionnaireItemProps, cx: Scope<QuestionnaireItemEvent>) -> impl IntoElement {
    let handle = use_questionnaire();
    let item = Item {
        id: new_id(),
        name: props.name,
        required: props.required,
        disabled: props.disabled,
        externally_invalid: props.invalid,
        multiple: props.multiple.get_untracked(),
        answers: signal(Vec::new()),
        selected: signal(Vec::new()),
        skipped: signal(false),
        checked_once: signal(false),
        resets: signal(0),
        emit: cx,
    };
    if let Some(handle) = handle {
        effect(move || untracked(|| handle.items.update(|items| items.push(item))));
        cleanup(move || {
            handle.items.update(|items| items.retain(|other| *other != item));
        });
    }
    let title = signal(SharedString::default());
    provide_context(ItemContext { item, title, descriptions: Counter::new() });
    let active = move || handle.is_none_or(|handle| handle.active() == Some(item));
    view()
        .app_class(move || Some(cn([ITEM, if active() { "" } else { "hidden" }])))
        .role(AccessibilityRole::Group)
        .label(move || title.get())
        .accessibility_elements_hidden(move || !active())
        .child(props.children)
}

/// The props of [`QuestionnaireTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireTitleProps {
    /// The question.
    pub text: Prop<SharedString>,
}

/// The question, which names its item for screen readers.
#[component]
pub fn QuestionnaireTitle(props: QuestionnaireTitleProps) -> impl IntoElement {
    let item = use_context::<ItemContext>();
    if let Some(item) = item {
        crate::report::report(item.title, move || props.text.get());
    }
    text(move || props.text.get()).app_class(move || {
        let described = item.is_some_and(|item| item.descriptions.any());
        Some(cn([TITLE, if described { TITLE_OVER_DESCRIPTION } else { "" }]))
    })
}

/// The props of [`QuestionnaireDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireDescriptionProps {
    /// How to answer it.
    pub text: Prop<SharedString>,
}

/// A line under the question.
#[component]
pub fn QuestionnaireDescription(props: QuestionnaireDescriptionProps) -> impl IntoElement {
    if let Some(item) = use_context::<ItemContext>() {
        item.descriptions.count_while(|| true);
    }
    text(move || props.text.get()).app_class(Some(SharedString::from(DESCRIPTION)))
}

/// The props of [`QuestionnaireChoices`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireChoicesProps {
    /// [`QuestionnaireChoice`]s, a [`QuestionnaireInput`].
    pub children: Prop<Children>,
}

/// The answers of an item: one stop of Tab, and the arrows move between
/// them, unless it takes several.
#[component]
pub fn QuestionnaireChoices(props: QuestionnaireChoicesProps) -> impl IntoElement {
    let item = use_context::<ItemContext>();
    let classes = Some(SharedString::from(CHOICES));
    if item.is_some_and(|item| item.item.multiple) {
        return view().app_class(classes).child(props.children).into_element();
    }
    nsh_base::radio_group()
        .accessibility_label(move || item.map(|item| item.title.get()))
        .invalid(move || item.is_some_and(|item| item.item.invalid()))
        .app_class(classes)
        .child(props.children)
        .into_element()
}

fn enlist(handle: Option<QuestionnaireHandle>, item: Item, answer: Answer) {
    let chosen = answer.default_value.with(|value| value.is_some());
    effect(move || {
        untracked(|| {
            item.answers.update(|answers| answers.push(answer));
            if chosen && (item.multiple || item.selected.with(Vec::is_empty)) {
                item.selected.update(|selected| selected.push(answer.id));
            }
        });
    });
    cleanup(move || {
        item.answers.update(|answers| answers.retain(|other| *other != answer));
        item.selected.update(|selected| selected.retain(|&id| id != answer.id));
    });
    if let Some(handle) = handle {
        answer.element.on_focus_in(move || handle.focused.set(Some(answer.id)));
        answer.element.on_focus_out(move || handle.left(answer));
    }
}

/// The props of [`QuestionnaireChoice`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireChoiceProps {
    /// Its value among the answers.
    pub value: Prop<SharedString>,
    /// Its text.
    pub label: Prop<SharedString>,
    /// A line under the label, muted.
    pub description: Prop<Option<SharedString>>,
    /// Chosen at first. Read when the choice is made.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// It cannot be chosen; half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Content under the texts.
    pub children: Prop<Children>,
}

/// A fixed answer: a radio, or a checkbox in an item that takes several.
#[component]
pub fn QuestionnaireChoice(props: QuestionnaireChoiceProps) -> impl IntoElement {
    let handle = use_questionnaire();
    let item = use_context::<ItemContext>().map(|item| item.item);
    let multiple = item.is_some_and(|item| item.multiple);
    let value = signal(props.value.get_untracked());
    crate::report::report(value, move || props.value.get());
    let answer = Answer {
        id: new_id(),
        kind: AnswerKind::Choice,
        value,
        disabled: computed(move || props.disabled.get()),
        element: element_ref(),
        default_value: stored(props.default_checked.get_untracked().then(|| props.value.get_untracked())),
    };
    if let Some(item) = item {
        enlist(handle, item, answer);
    }
    let checked = computed(move || item.is_some_and(|item| item.is_selected(answer.id)));
    let invalid = move || item.is_some_and(|item| item.invalid());
    let described = move || props.description.get().is_some();
    let choose = move |on: &bool| {
        if let Some(item) = item {
            item.select(answer.id, *on);
            if let Some(handle) = handle {
                handle.move_focus(item, answer);
            }
        }
    };
    let shortcut = move || {
        let index = item?.choices().iter().position(|other| *other == answer)?;
        shortcut_at(handle?.shortcuts.get(), index)
    };
    let mark_classes = move || Some(indicator_classes(multiple, checked.get(), described()));
    let texts = view()
        .app_class(Some(SharedString::from(LABEL)))
        .child(
            text(move || props.label.get())
                .app_class(move || described().then(|| SharedString::from("font-medium"))),
        )
        .child(dynamic(move || {
            props.description.get().map(|description| {
                text(description).app_class(Some(SharedString::from("text-muted-foreground"))).into_element()
            })
        }))
        .child(props.children);
    let badge = dynamic(move || {
        shortcut().map(|key| {
            view()
                .accessibility_elements_hidden(true)
                .app_class(Some(cn([SHORTCUT, beside(described())])))
                .child(text(SharedString::from(key.to_string())))
                .into_element()
        })
    });
    let classes = move || Some(choice_classes(checked.get(), invalid()));
    let name = move || {
        let label = props.label.get();
        Some(match props.description.get() {
            Some(description) => SharedString::from(format!("{label}, {description}")),
            None => label,
        })
    };
    if multiple {
        nsh_base::checkbox()
            .checked(checked)
            .disabled(props.disabled)
            .invalid(invalid)
            .accessibility_label(name)
            .on_change(choose)
            .element_ref(&answer.element)
            .app_class(classes)
            .indicator_class(mark_classes)
            .indicator(dynamic(move || {
                checked.get().then(|| icon(IconName::Check).app_class(Some(SharedString::from(CHECK))))
            }))
            .child(texts)
            .child(badge)
            .into_element()
    } else {
        let mark = view()
            .accessibility_elements_hidden(true)
            .app_class(mark_classes)
            .child(when(checked, || view().app_class(Some(SharedString::from(DOT)))));
        nsh_base::radio()
            .checked(checked)
            .disabled(props.disabled)
            .accessibility_label(name)
            .on_change(choose)
            .element_ref(&answer.element)
            .app_class(classes)
            .child(mark)
            .child(texts)
            .child(badge)
            .into_element()
    }
}

/// The props of [`QuestionnaireInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireInputProps {
    /// What screen readers call it; a placeholder is not a name.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Shown while it is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Its text at first, which makes it the answer. Read when the input is
    /// made.
    pub default_value: Prop<Option<SharedString>>,
    /// No focus, no editing, half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`QuestionnaireInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionnaireInputEvent {
    /// The user changed the text: the text now.
    #[args(value)]
    Change(SharedString),
}

/// An answer in the user's own words: the item's answer while it is not
/// empty, in place of a choice unless the item takes several.
#[component]
pub fn QuestionnaireInput(props: QuestionnaireInputProps, cx: Scope<QuestionnaireInputEvent>) -> impl IntoElement {
    let handle = use_questionnaire();
    let item = use_context::<ItemContext>().map(|item| item.item);
    let default = props.default_value.get_untracked().filter(|text| !text.trim().is_empty());
    let answer = Answer {
        id: new_id(),
        kind: AnswerKind::Input,
        value: signal(default.clone().unwrap_or_default()),
        disabled: computed(move || props.disabled.get()),
        element: element_ref(),
        default_value: stored(default),
    };
    if let Some(item) = item {
        enlist(handle, item, answer);
    }
    let invalid = move || item.is_some_and(|item| item.invalid());
    nsh_core::element::input()
        .element_ref(&answer.element)
        .value(move || answer.value.get().to_string())
        .placeholder(move || props.placeholder.get().map(|p| p.to_string()).unwrap_or_default())
        .disabled(props.disabled)
        .optional_label(props.accessibility_label)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid(),
            ..AccessibilityState::default()
        })
        .app_class(move || Some(cn([INPUT, if invalid() { INPUT_INVALID } else { "" }])))
        .on_change(move |text: &str| {
            let text = SharedString::from(text.to_owned());
            answer.value.set(text.clone());
            if let Some(item) = item {
                item.select(answer.id, !text.trim().is_empty());
            }
            cx.emit(QuestionnaireInputEvent::Change(text));
        })
        .on_submit(move |text: &str| {
            if let Some(handle) = handle
                && !text.trim().is_empty()
            {
                handle.confirm();
            }
        })
}

/// The props of [`QuestionnaireError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireErrorProps {
    /// What is wrong; without it, that an answer is missing.
    pub text: Prop<Option<SharedString>>,
}

/// Why the questionnaire does not go on: shown, and said by screen readers,
/// while the item is invalid.
#[component]
pub fn QuestionnaireError(props: QuestionnaireErrorProps) -> impl IntoElement {
    let item = use_context::<ItemContext>().map(|item| item.item);
    let invalid = computed(move || item.is_some_and(|item| item.invalid()));
    text(move || {
        props.text.get().unwrap_or_else(|| {
            SharedString::from(if item.is_some_and(|item| item.required.get()) {
                "Choose an answer to continue."
            } else {
                "Choose an answer or skip this question."
            })
        })
    })
    .role(AccessibilityRole::Alert)
    .accessibility_elements_hidden(move || !invalid.get())
    .app_class(move || Some(cn([ERROR, if invalid.get() { "" } else { "hidden" }])))
}

/// The props of [`QuestionnaireActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireActionsProps {
    /// [`QuestionnairePrevious`], [`QuestionnaireSkip`],
    /// [`QuestionnaireNext`] and [`QuestionnaireSubmit`].
    pub children: Prop<Children>,
}

/// The row of buttons: back at its start, the others at its end.
#[component]
pub fn QuestionnaireActions(props: QuestionnaireActionsProps) -> impl IntoElement {
    view().app_class(Some(SharedString::from(ACTIONS))).child(props.children)
}

/// The props of [`QuestionnairePrevious`] and [`QuestionnaireSkip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireQuietButtonProps {
    /// Its text; without it, what it does.
    pub label: Prop<Option<SharedString>>,
    /// A [`crate::Button`] variant; shadcn's default is `outline`.
    #[prop(default = ButtonVariant::Outline)]
    pub variant: Prop<ButtonVariant>,
    /// A [`crate::Button`] size.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// No presses, half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The props of [`QuestionnaireNext`] and [`QuestionnaireSubmit`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireForwardButtonProps {
    /// Its text; without it, what it does.
    pub label: Prop<Option<SharedString>>,
    /// A [`crate::Button`] variant.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// A [`crate::Button`] size.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// No presses, half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

struct Action {
    label: Prop<Option<SharedString>>,
    fallback: &'static str,
    variant: Prop<ButtonVariant>,
    size: Prop<ButtonSize>,
    disabled: Prop<bool>,
    place: &'static str,
}

fn action(
    action: Action,
    shows: impl Fn(QuestionnaireHandle) -> bool + 'static,
    act: impl Fn(QuestionnaireHandle) + Copy + 'static,
) -> impl IntoElement {
    let handle = use_questionnaire();
    let shows = computed(move || handle.is_some_and(&shows));
    let Action { label, fallback, variant, size, disabled, place } = action;
    when(shows, move || {
        button()
            .label(move || Some(label.get().unwrap_or_else(|| SharedString::from(fallback))))
            .variant(variant)
            .size(size)
            .disabled(disabled)
            .app_class(Some(SharedString::from(place)))
            .on_press(move || {
                if let Some(handle) = handle {
                    act(handle);
                }
            })
    })
}

/// Goes back an item; not there on the first.
#[component]
pub fn QuestionnairePrevious(props: QuestionnaireQuietButtonProps) -> impl IntoElement {
    action(
        Action {
            label: props.label,
            fallback: "Previous",
            variant: props.variant,
            size: props.size,
            disabled: props.disabled,
            place: PREVIOUS,
        },
        |handle| handle.current() > 1,
        QuestionnaireHandle::previous,
    )
}

/// Leaves the item without an answer; not there on a required one.
#[component]
pub fn QuestionnaireSkip(props: QuestionnaireQuietButtonProps) -> impl IntoElement {
    action(
        Action {
            label: props.label,
            fallback: "Skip",
            variant: props.variant,
            size: props.size,
            disabled: props.disabled,
            place: SKIP,
        },
        |handle| handle.total() > 0 && !handle.is_required(),
        QuestionnaireHandle::skip,
    )
}

/// Goes on to the next item, once this one has its answer; not there on the
/// last.
#[component]
pub fn QuestionnaireNext(props: QuestionnaireForwardButtonProps) -> impl IntoElement {
    action(
        Action {
            label: props.label,
            fallback: "Next",
            variant: props.variant,
            size: props.size,
            disabled: props.disabled,
            place: FORWARD,
        },
        |handle| handle.total() > 0 && !handle.is_last(),
        QuestionnaireHandle::next,
    )
}

/// Gives the answers, once every item has its own; there on the last.
#[component]
pub fn QuestionnaireSubmit(props: QuestionnaireForwardButtonProps) -> impl IntoElement {
    action(
        Action {
            label: props.label,
            fallback: "Submit",
            variant: props.variant,
            size: props.size,
            disabled: props.disabled,
            place: FORWARD,
        },
        QuestionnaireHandle::is_last,
        QuestionnaireHandle::submit,
    )
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Questionnaire>();
    registry.register::<QuestionnaireProgress>();
    registry.register::<QuestionnaireItem>();
    registry.register::<QuestionnaireTitle>();
    registry.register::<QuestionnaireDescription>();
    registry.register::<QuestionnaireChoices>();
    registry.register::<QuestionnaireChoice>();
    registry.register::<QuestionnaireInput>();
    registry.register::<QuestionnaireError>();
    registry.register::<QuestionnaireActions>();
    registry.register::<QuestionnairePrevious>();
    registry.register::<QuestionnaireSkip>();
    registry.register::<QuestionnaireNext>();
    registry.register::<QuestionnaireSubmit>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![
            cn([QUESTIONNAIRE, PROGRESS, ITEM, "hidden", TITLE, TITLE_OVER_DESCRIPTION, DESCRIPTION]),
            cn([CHOICES, DOT, CHECK, LABEL, SHORTCUT, INPUT, INPUT_INVALID, ERROR]),
            cn([ACTIONS, PREVIOUS, SKIP, FORWARD]),
        ];
        for a in [false, true] {
            for b in [false, true] {
                all.push(choice_classes(a, b));
                all.push(indicator_classes(a, b, a));
                all.push(indicator_classes(a, b, !a));
            }
        }
        for classes in all {
            let unknown = crate::cn::unknown_classes(&classes);
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }
}
