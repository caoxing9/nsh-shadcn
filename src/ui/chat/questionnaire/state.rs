//! What a questionnaire knows: its items in order, the active one, the
//! answers of each, and the moves between them (`@shadcn/react`'s
//! `useQuestionnaireRoot` and `useQuestionnaireItem`).

use std::cell::Cell;

use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use super::{
    QuestionnaireAnswer, QuestionnaireEvent, QuestionnaireItemEvent, QuestionnaireShortcuts, QuestionnaireStatus,
};

thread_local! {
    static NEXT_ID: Cell<u32> = const { Cell::new(0) };
}

pub(super) fn new_id() -> u32 {
    NEXT_ID.with(|next| {
        let id = next.get();
        next.set(id.wrapping_add(1));
        id
    })
}

pub(super) fn shortcut_at(mode: QuestionnaireShortcuts, index: usize) -> Option<char> {
    match mode {
        QuestionnaireShortcuts::None => None,
        QuestionnaireShortcuts::Letters => ('A'..='Z').nth(index),
        QuestionnaireShortcuts::Numbers => ('1'..='9').nth(index),
    }
}

pub(super) fn shortcut_index(mode: QuestionnaireShortcuts, key: &str) -> Option<usize> {
    let mut chars = key.chars();
    let (Some(key), None) = (chars.next(), chars.next()) else {
        return None;
    };
    let key = key.to_ascii_uppercase();
    (0..26).find(|&index| shortcut_at(mode, index) == Some(key))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AnswerKind {
    Choice,
    Input,
}

#[derive(Clone, Copy)]
pub(super) struct Answer {
    pub(super) id: u32,
    pub(super) kind: AnswerKind,
    pub(super) value: Signal<SharedString>,
    pub(super) disabled: Memo<bool>,
    pub(super) element: ElementRef,
    pub(super) default_value: Stored<Option<SharedString>>,
}

impl Answer {
    pub(super) fn focus_once_drawn(self) {
        request_animation_frame(move |_| self.element.focus());
    }
}

impl PartialEq for Answer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Clone, Copy)]
pub(super) struct Item {
    pub(super) id: u32,
    pub(super) name: Prop<SharedString>,
    pub(super) required: Prop<bool>,
    pub(super) disabled: Prop<bool>,
    pub(super) externally_invalid: Prop<bool>,
    pub(super) multiple: bool,
    pub(super) answers: Signal<Vec<Answer>>,
    pub(super) selected: Signal<Vec<u32>>,
    pub(super) skipped: Signal<bool>,
    pub(super) checked_once: Signal<bool>,
    pub(super) resets: Signal<u32>,
    pub(super) emit: Scope<QuestionnaireItemEvent>,
}

impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Item {
    pub(super) fn status(self) -> QuestionnaireStatus {
        let selected = self.selected.get();
        if self.skipped.get() {
            QuestionnaireStatus::Skipped
        } else if self.answers.with(|answers| {
            answers.iter().any(|a| !a.disabled.get() && selected.contains(&a.id))
        }) {
            QuestionnaireStatus::Answered
        } else {
            QuestionnaireStatus::Unanswered
        }
    }

    fn valid(self) -> bool {
        let status = self.status();
        self.disabled.get()
            || (status == QuestionnaireStatus::Skipped && !self.required.get())
            || (status == QuestionnaireStatus::Answered && !self.externally_invalid.get())
    }

    pub(super) fn invalid(self) -> bool {
        let skipped = self.status() == QuestionnaireStatus::Skipped && !self.required.get();
        !self.disabled.get()
            && !skipped
            && (self.externally_invalid.get() || (self.checked_once.get() && !self.valid()))
    }

    pub(super) fn is_selected(self, answer: u32) -> bool {
        self.selected.with(|selected| selected.contains(&answer))
    }

    pub(super) fn select(self, answer: u32, on: bool) {
        let before = untracked(|| self.status());
        self.skipped.set(false);
        self.selected.update(|selected| {
            selected.retain(|&id| id != answer && (!on || self.multiple));
            if on {
                selected.push(answer);
            }
        });
        self.tell_status(before);
    }

    fn skip(self) {
        let before = untracked(|| self.status());
        self.selected.set(Vec::new());
        self.skipped.set(true);
        self.tell_status(before);
    }

    fn reset(self) {
        let before = untracked(|| self.status());
        self.checked_once.set(false);
        self.skipped.set(false);
        let answers = self.answers.get_untracked();
        let defaults = answers.iter().filter_map(|answer| {
            let default = answer.default_value.with(|value| value.clone());
            if answer.kind == AnswerKind::Input {
                answer.value.set(default.clone().unwrap_or_default());
            }
            default.map(|_| answer.id)
        });
        let kept = if self.multiple { usize::MAX } else { 1 };
        self.selected.set(defaults.take(kept).collect());
        self.resets.update(|n| *n += 1);
        self.tell_status(before);
    }

    fn tell_status(self, before: QuestionnaireStatus) {
        let now = untracked(|| self.status());
        if now != before {
            self.emit.emit(QuestionnaireItemEvent::StatusChange(now));
        }
    }

    fn validate(self) -> bool {
        self.checked_once.set(true);
        untracked(|| self.valid())
    }

    pub(super) fn choices(self) -> Vec<Answer> {
        self.answers.with(|answers| {
            answers
                .iter()
                .filter(|a| a.kind == AnswerKind::Choice && !a.disabled.get())
                .copied()
                .collect()
        })
    }

    fn focus(self) {
        let enabled: Vec<_> = untracked(|| {
            self.answers
                .with(|answers| answers.iter().filter(|a| !a.disabled.get()).copied().collect())
        });
        let selected = self.selected.get_untracked();
        let with_keyboard = untracked(input_modality) == Some(InputModality::Keyboard);
        let first = enabled
            .iter()
            .find(|a| selected.contains(&a.id))
            .or(enabled.first())
            .filter(|a| a.kind == AnswerKind::Choice || with_keyboard)
            .copied();
        if let Some(answer) = first {
            answer.focus_once_drawn();
        }
    }

    fn answer(self) -> QuestionnaireAnswer {
        let selected = self.selected.get_untracked();
        QuestionnaireAnswer {
            name: self.name.get_untracked(),
            status: untracked(|| self.status()),
            values: self.answers.with_untracked(|answers| {
                answers
                    .iter()
                    .filter(|a| selected.contains(&a.id) && !a.disabled.get_untracked())
                    .map(|a| a.value.get_untracked())
                    .collect()
            }),
        }
    }
}

/// The questionnaire around the current view: where it is, and the moves
/// its buttons make, for controls of the app's own ([`use_questionnaire`]).
#[derive(Clone, Copy)]
pub struct QuestionnaireHandle {
    pub(super) items: Signal<Vec<Item>>,
    pub(super) order: Prop<Vec<SharedString>>,
    pub(super) controlled: Prop<Option<SharedString>>,
    pub(super) own: Signal<Option<SharedString>>,
    pub(super) default_item: Stored<Option<SharedString>>,
    pub(super) shortcuts: Prop<QuestionnaireShortcuts>,
    pub(super) focused: Signal<Option<u32>>,
    pub(super) focus_after_blur: Stored<Option<Answer>>,
    pub(super) emit: Scope<QuestionnaireEvent>,
}

/// The [`QuestionnaireHandle`] of the [`super::Questionnaire`] around the
/// current view.
pub fn use_questionnaire() -> Option<QuestionnaireHandle> {
    use_context::<QuestionnaireHandle>()
}

impl QuestionnaireHandle {
    pub(super) fn enabled(self) -> Vec<Item> {
        let mut items: Vec<_> =
            self.items.with(|items| items.iter().filter(|item| !item.disabled.get()).copied().collect());
        let order = self.order.get();
        if !order.is_empty() {
            let place = |item: &Item| {
                let name = item.name.get();
                order.iter().position(|n| *n == name).unwrap_or(usize::MAX)
            };
            items.sort_by_key(place);
        }
        items
    }

    pub(super) fn move_focus(self, item: Item, to: Answer) {
        let focused = self.focused.get_untracked().filter(|&id| id != to.id);
        let other = item
            .answers
            .with_untracked(|answers| answers.iter().find(|a| Some(a.id) == focused).copied());
        match other {
            Some(other) if !item.multiple => {
                self.focus_after_blur.with(|next| *next = Some(to));
                other.element.blur();
            }
            _ => to.focus_once_drawn(),
        }
    }

    pub(super) fn left(self, answer: Answer) {
        if self.focused.get_untracked() == Some(answer.id) {
            self.focused.set(None);
        }
        if let Some(next) = self.focus_after_blur.with(|next| next.take()) {
            next.focus_once_drawn();
        }
    }

    fn position(self) -> Option<(Vec<Item>, usize)> {
        let items = self.enabled();
        let wanted = self.controlled.get().or_else(|| self.own.get());
        let at = wanted
            .and_then(|name| items.iter().position(|item| item.name.get() == name))
            .unwrap_or(0);
        (!items.is_empty()).then_some((items, at))
    }

    pub(super) fn active(self) -> Option<Item> {
        self.position().map(|(items, at)| items[at])
    }

    /// The active item's place, from 1; 0 without items.
    pub fn current(self) -> usize {
        self.position().map_or(0, |(_, at)| at + 1)
    }

    /// How many items there are, without the disabled ones.
    pub fn total(self) -> usize {
        self.enabled().len()
    }

    /// Whether the active item is the last.
    pub fn is_last(self) -> bool {
        self.position().is_some_and(|(items, at)| at + 1 == items.len())
    }

    /// The active item's name.
    pub fn item(self) -> Option<SharedString> {
        self.active().map(|item| item.name.get())
    }

    /// Whether the active item has an answer, was skipped, or neither.
    pub fn status(self) -> Option<QuestionnaireStatus> {
        self.active().map(Item::status)
    }

    /// Whether the active item cannot be skipped.
    pub fn is_required(self) -> bool {
        self.active().is_some_and(|item| item.required.get())
    }

    /// Shows the item `name`.
    pub fn go_to(self, name: impl Into<SharedString>) {
        let name = name.into();
        if untracked(|| self.item()).as_ref() == Some(&name) {
            return;
        }
        if self.controlled.get_untracked().is_none() {
            self.own.set(Some(name.clone()));
        }
        self.emit.emit(QuestionnaireEvent::ItemChange(name.clone()));
        let target = untracked(|| self.active()).filter(|item| item.name.get_untracked() == name);
        if let Some(item) = target {
            item.focus();
        }
    }

    /// Goes back an item.
    pub fn previous(self) {
        if let Some((items, at)) = untracked(|| self.position())
            && at > 0
        {
            self.go_to(items[at - 1].name.get_untracked());
        }
    }

    /// Goes to the next item once the active one is answered or skipped;
    /// else shows its error.
    pub fn next(self) {
        let Some((items, at)) = untracked(|| self.position()) else {
            return;
        };
        if at + 1 == items.len() {
            return;
        }
        if items[at].validate() {
            self.go_to(items[at + 1].name.get_untracked());
        } else {
            items[at].focus();
        }
    }

    /// Leaves the active item without an answer, unless it is required, and
    /// goes on: to the next, or submits the last.
    pub fn skip(self) {
        let Some((items, at)) = untracked(|| self.position()) else {
            return;
        };
        if items[at].required.get_untracked() {
            return;
        }
        items[at].skip();
        if at + 1 < items.len() {
            self.go_to(items[at + 1].name.get_untracked());
        } else {
            self.submit();
        }
    }

    /// Gives the answers with `onSubmit` once every item is answered or
    /// skipped; else shows the first one that is not, with its error.
    pub fn submit(self) {
        let items = untracked(|| self.enabled());
        let mut invalid = None;
        for item in &items {
            if !item.validate() {
                invalid = invalid.or(Some(*item));
            }
        }
        if let Some(item) = invalid {
            if untracked(|| self.active()) == Some(item) {
                item.focus();
            } else {
                self.go_to(item.name.get_untracked());
            }
            return;
        }
        self.emit.emit(QuestionnaireEvent::Submit(items.into_iter().map(Item::answer).collect()));
    }

    /// Next, or submit on the last item.
    pub fn confirm(self) {
        if untracked(|| self.is_last()) {
            self.submit();
        } else {
            self.next();
        }
    }

    /// Takes every answer back to its default, and shows the first item.
    pub fn reset(self) {
        for item in self.items.get_untracked() {
            item.reset();
        }
        let first = self
            .default_item
            .with(|name| name.clone())
            .or_else(|| untracked(|| self.enabled()).first().map(|item| item.name.get_untracked()));
        if let Some(first) = first {
            self.go_to(first);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_letters_or_digits_and_run_out() {
        use QuestionnaireShortcuts::{Letters, None as Off, Numbers};
        assert_eq!(shortcut_at(Letters, 0), Some('A'));
        assert_eq!(shortcut_at(Letters, 26), None);
        assert_eq!(shortcut_at(Numbers, 8), Some('9'));
        assert_eq!(shortcut_at(Numbers, 9), None);
        assert_eq!(shortcut_at(Off, 0), None);
    }

    #[test]
    fn a_key_finds_the_answer_it_is_shown_on() {
        use QuestionnaireShortcuts::{Letters, None as Off, Numbers};
        assert_eq!(shortcut_index(Letters, "b"), Some(1));
        assert_eq!(shortcut_index(Letters, "B"), Some(1));
        assert_eq!(shortcut_index(Letters, "1"), None);
        assert_eq!(shortcut_index(Numbers, "3"), Some(2));
        assert_eq!(shortcut_index(Numbers, "0"), None);
        assert_eq!(shortcut_index(Letters, "Enter"), None);
        assert_eq!(shortcut_index(Off, "a"), None);
    }
}
