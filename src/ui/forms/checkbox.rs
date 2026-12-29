//! [`Checkbox`], after shadcn/ui's `checkbox.tsx` (new-york-v4).
//!
//! Behavior is `nsh_base`'s `Checkbox` (presses, Space and Return, the
//! checkbox role); its root carries shadcn's `CheckboxPrimitive.Root`
//! classes and its indicator shadcn's `CheckboxPrimitive.Indicator`
//! classes. The classes are shadcn's, word for word, except:
//!
//! - `data-[state=checked]:` is `checked:`: NSH's variant of the checked
//!   state the root reports.
//! - `focus-visible:checked:border-primary` is added: in CSS
//!   `data-[state=checked]:border-primary` comes after
//!   `focus-visible:border-ring`, so a focused checked box keeps its primary
//!   border; NSH ranks `checked:` below the interaction states.
//! - `peer` is left out (NSH has no `peer-*`): a label beside a disabled
//!   checkbox dims itself.
//! - `flex items-center justify-center` is added: the root is a `<button>`
//!   in shadcn, which centers its content.
//! - `border` is `border border-input` already in shadcn.
//! - On a touch screen it takes presses 8 points around the box.
//! - Radix's `checked="indeterminate"` is the `indeterminate` prop. It looks
//!   as shadcn draws it in every style, the unchecked box holding the same
//!   check mark, and screen readers say it is mixed.

use nsh_core::prelude::*;

use super::field::{FieldContext, control_name};
use super::state::Controllable;
use crate::cn::cn;
use crate::icon::{IconName, icon};
use crate::style::{Style, data, styled};
use crate::touch::control_slop;

const ROOT: &str = "size-4 shrink-0 rounded-[4px] border border-input shadow-xs transition-shadow \
    outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 \
    disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive \
    aria-invalid:ring-destructive/20 checked:border-primary checked:bg-primary \
    checked:text-primary-foreground dark:bg-input/30 dark:aria-invalid:ring-destructive/40 \
    dark:checked:bg-primary focus-visible:checked:border-primary flex items-center justify-center";

const INDICATOR: &str = "grid place-content-center text-current transition-none";

const CHECK: &str = "size-3.5";

const IN_FIELD_WITH_CONTENT: &str = "mt-px";

/// The props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Checked or not (controlled): the app keeps the value and sets the
    /// one `onCheckedChange` asks for. Without it the checkbox keeps its
    /// own, from `defaultChecked`.
    pub checked: Prop<Option<bool>>,
    /// Checked at first, while `checked` is not set.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Neither checked nor unchecked, whatever `checked` is: a "select all"
    /// over a partial selection (Radix's `checked="indeterminate"`). The app
    /// keeps it; a press asks for checked.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// No presses, half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value fails the app's checks: a destructive border and ring
    /// (shadcn's `aria-invalid`).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// What screen readers say: what the checkbox is for (shadcn's label
    /// is a separate `Label`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The events of a [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// It was pressed: the value it asks for (Radix's `onCheckedChange`).
    #[args(checked)]
    CheckedChange(bool),
}

pub(crate) fn root_classes(style: Style, in_field_with_content: bool) -> SharedString {
    cn([
        style.of(ROOT, &data::CHECKBOX),
        if in_field_with_content {
            IN_FIELD_WITH_CONTENT
        } else {
            ""
        },
    ])
}

/// shadcn's Checkbox: `<Checkbox defaultChecked onCheckedChange={..} />`.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let checked = Controllable::new(props.checked, props.default_checked.get_untracked());
    let field = use_context::<FieldContext>();
    let toggle = move || {
        if props.disabled.get_untracked() {
            return;
        }
        let next = props.indeterminate.get_untracked() || !checked.get_untracked();
        checked.set(next);
        cx.emit(CheckboxEvent::CheckedChange(next));
    };
    if let Some(field) = field {
        field.control(toggle, move || checked.get());
    }
    nsh_base::checkbox()
        .hit_slop(control_slop)
        .checked(move || checked.get())
        .indeterminate(props.indeterminate)
        .disabled(props.disabled)
        .invalid(props.invalid)
        .accessibility_label(control_name(props.accessibility_label))
        .on_change(move |_: &bool| toggle())
        .app_class(move || Some(root_classes(Style::current(), field.is_some_and(|f| f.has_content()))))
        .indicator_class(styled(INDICATOR, &data::CHECKBOX_INDICATOR))
        .indicator(mark(move || checked.get() || props.indeterminate.get()))
}

fn mark(shown: impl Fn() -> bool + 'static) -> impl IntoElement {
    dynamic(move || {
        shown().then(|| icon(IconName::Check).app_class(styled(CHECK, &data::CHECKBOX_GLYPH)))
    })
}

pub(crate) fn select_checkbox(
    label: &'static str,
    checked: impl Fn() -> bool + Clone + 'static,
    indeterminate: impl Fn() -> bool + Clone + 'static,
    change: impl Fn(bool) + 'static,
) -> AnyElement {
    let (on, mixed) = (checked.clone(), indeterminate.clone());
    nsh_base::checkbox()
        .checked(checked)
        .indeterminate(indeterminate)
        .accessibility_label(Some(SharedString::from(label)))
        .on_change(move |on: &bool| change(*on))
        .app_class(move || Some(root_classes(Style::current(), false)))
        .indicator_class(styled(INDICATOR, &data::CHECKBOX_INDICATOR))
        .indicator(mark(move || on() || mixed()))
        .into_element()
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Checkbox>();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(style: Style) -> [&'static str; 3] {
        [
            style.of(ROOT, &data::CHECKBOX),
            style.of(INDICATOR, &data::CHECKBOX_INDICATOR),
            style.of(CHECK, &data::CHECKBOX_GLYPH),
        ]
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        for style in Style::ALL {
            let [_, indicator, check] = drawn(style);
            for in_field in [false, true] {
                let all = format!("{} {indicator} {check}", root_classes(style, in_field));
                let unknown = crate::cn::unknown_classes(&all);
                assert!(unknown.is_empty(), "{}: classes NSH does not know: {unknown:?}", style.name());
            }
        }
    }

    #[test]
    fn indeterminate_is_the_unchecked_box_with_the_check_mark_in_every_style() {
        for style in Style::ALL {
            let [root, indicator, check] = drawn(style);
            assert!(root.contains("checked:bg-primary"), "{}: only checked fills", style.name());
            assert!(!root.contains("indeterminate:"), "{}: no look of its own", style.name());
            assert!(indicator.contains("text-current"), "{}: the mark is the text's color", style.name());
            assert!(check.contains("size-"), "{}: the mark has a size", style.name());
        }
    }
}
