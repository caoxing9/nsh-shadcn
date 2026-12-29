//! [`Dialog`] and its parts, after shadcn/ui's `dialog.tsx` (new-york-v4).
//!
//! Behavior: the root keeps the open state (controlled with `open`, or its
//! own from `default_open`); its `trigger` slot toggles it (Radix's
//! `DialogTrigger asChild`); the content is presented in `nsh_base::dialog()`,
//! the core's modal layer, which keeps screen readers and the keyboard focus
//! to it and hears Escape. A press on the overlay, Escape, [`DialogClose`]
//! and the close button close it.
//!
//! The classes are shadcn's, word for word, except:
//!
//! - `border` is `border border-border` (NSH has no global border color).
//! - The `data-[state=open|closed]:animate-in / animate-out fade-* zoom-*`
//!   classes and `duration-200` are tw-animate-css keyframes, which NSH does
//!   not have: the modal layer fades in and out as a whole
//!   (`ModalAnimation::Fade`), overlay and content together, without the
//!   content's `zoom-in-95`.
//! - `max-w-[calc(100%-2rem)]`: NSH has no `calc()` in sizes; at the `sm:`
//!   breakpoint and above (640 points) `sm:max-w-lg` takes its place anyway.
//! - `fixed top-[50%] left-[50%] translate-x-[-50%] translate-y-[-50%]`: the
//!   content is centered by a `fixed inset-0 flex items-center
//!   justify-center p-4` box around it instead. NSH's translate moves what
//!   is drawn, not the laid-out box that presses reach, so the lower half
//!   of a dialog taller than half the window was drawn but not pressable.
//! - The close button's `[&_svg]:…` size its icon: the icon takes `size-4`.
//!   Its `data-[state=open]:…` classes never match in shadcn (Radix's
//!   `Close` has no `data-state`) and are left out.
//! - `DialogOverlay` is drawn by the root, under the content, rather than by
//!   `DialogContent`: the content is the modal's own part, so the app's
//!   classes on it (`.app_class("sm:max-w-[425px]")`) style the card.
//! - `fixed` boxes are fixed to the modal layer, which covers the window.
//! - `text-base` is added to the content: a portal's content inherits the
//!   page body's text (the browser's 16 px, on Tailwind's base line height
//!   1.5), which NSH's text, 14 points by default, does not have.

use nsh_core::prelude::*;

use super::open::{OpenContext, close, trigger};
use crate::cn::cn;
use crate::icon::{IconName, icon};
use crate::style::{Style, data, styled};
use crate::ui::button::{ButtonSize, ButtonVariant, button_classes_in};

pub(crate) const OVERLAY: &str = "fixed inset-0 z-50 bg-black/50";

const CONTENT: &str = "relative z-50 grid w-full \
    gap-4 rounded-lg border border-border bg-background p-6 \
    shadow-lg outline-none sm:max-w-lg text-base";

pub(crate) const CENTER: &str = "fixed inset-0 z-50 flex items-center justify-center p-4";

pub(crate) const CLOSE: &str = "absolute top-4 right-4 rounded-xs opacity-70 \
    ring-offset-background transition-opacity hover:opacity-100 focus:ring-2 focus:ring-ring \
    focus:ring-offset-2 focus:outline-hidden disabled:pointer-events-none";

const HEADER: &str = "flex flex-col gap-2 text-center sm:text-left";
const FOOTER: &str = "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
const TITLE: &str = "text-lg leading-none font-semibold";
const DESCRIPTION: &str = "text-sm text-muted-foreground";

pub(crate) fn modal(
    state: OpenContext,
    role: AccessibilityRole,
    overlay_closes: bool,
    overlay: impl Fn() -> Option<SharedString> + Clone + 'static,
    content: Prop<Children>,
) -> AnyElement {
    let shown = state.clone();
    when(
        move || shown.get(),
        move || {
            let title = state.title;
            let description = state.description;
            let cancel = state.clone();
            let press = state.clone();
            let overlay = overlay.clone();
            nsh_base::dialog()
                .role(role)
                .animation(ModalAnimation::Fade)
                .label(move || title.get().unwrap_or_default())
                .accessibility_description(move || description.get().unwrap_or_default())
                .close_on_escape(false)
                .on_cancel(move || cancel.set(false))
                .flex_1()
                .child(
                    view()
                        .app_class(overlay)
                        .focusable(false)
                        .on_press(move || {
                            if overlay_closes {
                                press.set(false)
                            }
                        }),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(CENTER)))
                        .pointer_events(PointerEvents::BoxNone)
                        .child(content),
                )
        },
    )
    .into_element()
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Open (controlled): the app owns the value and changes it in
    /// `on_open_change`. Without it the dialog keeps its own state.
    pub open: Prop<Option<bool>>,
    /// Open at first, while `open` is not set.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// What opens it (shadcn's `DialogTrigger asChild`): pressing the app's
    /// element toggles the dialog.
    pub trigger: Prop<Option<Slot>>,
    /// The [`DialogContent`], made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// It asks to open or close (the trigger, the overlay, Escape, a close
    /// button): set `open` to follow it.
    #[args(open)]
    OpenChange(bool),
}

/// shadcn's Dialog: a window over the page, over a dimmed overlay.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(DialogEvent::OpenChange(open))
    })
    .provide();
    view()
        .child(trigger(props.trigger, state.clone()))
        .child(modal(state, AccessibilityRole::Dialog, true, styled(OVERLAY, &data::DIALOG_OVERLAY), props.children))
}

/// The props of [`DialogContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogContentProps {
    /// The close button in the top right corner (default true).
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// The header, the body and the footer.
    pub children: Prop<Children>,
}

fn close_classes(style: Style) -> SharedString {
    if style.is_new_york() {
        return CLOSE.into();
    }
    let button = button_classes_in(style, ButtonVariant::Ghost, ButtonSize::IconSm, false);
    cn([&button, style.of("", &data::DIALOG_CLOSE)])
}

pub(crate) fn close_button(
    classes: impl Fn() -> Option<SharedString> + 'static,
    icon_classes: impl Fn() -> Option<SharedString> + 'static,
    state: OpenContext,
) -> View {
    view()
        .role(AccessibilityRole::Button)
        .label("Close")
        .cursor_pointer()
        .app_class(classes)
        .hit_slop(crate::touch::corner_button_slop)
        .on_press(move || state.set(false))
        .child(icon(IconName::X).app_class(icon_classes))
}

/// shadcn's DialogContent: the card in the middle of the window.
#[component]
pub fn DialogContent(props: DialogContentProps) -> impl IntoElement {
    let state = OpenContext::of("DialogContent");
    view()
        .app_class(styled(CONTENT, &data::DIALOG_CONTENT))
        .child(props.children)
        .child(when(
            move || props.show_close_button.get(),
            move || {
                close_button(
                    || Some(close_classes(Style::current())),
                    || Some(ButtonSize::IconSm.icon_class()),
                    state.clone(),
                )
            },
        ))
}

/// The props of [`DialogHeader`] and [`DialogFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogHeaderProps {
    /// The title and the description.
    pub children: Prop<Children>,
}

/// shadcn's DialogHeader: the title over the description.
#[component]
pub fn DialogHeader(props: DialogHeaderProps) -> impl IntoElement {
    view().app_class(styled(HEADER, &data::DIALOG_HEADER)).child(props.children)
}

/// The props of [`DialogFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogFooterProps {
    /// An outline "Close" button after the children (default false).
    #[prop(default)]
    pub show_close_button: Prop<bool>,
    /// The actions.
    pub children: Prop<Children>,
}

/// shadcn's DialogFooter: the actions, at the end of a row from the `sm:`
/// breakpoint, stacked (the first at the bottom) below it.
#[component]
pub fn DialogFooter(props: DialogFooterProps) -> impl IntoElement {
    let state = OpenContext::of("DialogFooter");
    view()
        .app_class(styled(FOOTER, &data::DIALOG_FOOTER))
        .child(props.children)
        .child(when(
            move || props.show_close_button.get(),
            move || {
                let state = state.clone();
                crate::button("Close").outline().on_press(move || state.set(false))
            },
        ))
}

/// The props of [`DialogTitle`] and [`DialogDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTitleProps {
    /// What it says.
    pub text: Prop<SharedString>,
}

/// shadcn's DialogTitle: it names the dialog for screen readers too.
#[component]
pub fn DialogTitle(props: DialogTitleProps) -> impl IntoElement {
    OpenContext::of("DialogTitle").register_title(move || Some(props.text.get()));
    text(props.text).app_class(styled(TITLE, &data::DIALOG_TITLE))
}

/// shadcn's DialogDescription: muted text under the title, the dialog's
/// description for screen readers.
#[component]
pub fn DialogDescription(props: DialogTitleProps) -> impl IntoElement {
    OpenContext::of("DialogDescription").register_description(move || Some(props.text.get()));
    text(props.text).app_class(styled(DESCRIPTION, &data::DIALOG_DESCRIPTION))
}

/// The props of [`DialogClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogCloseProps {
    /// The app's element that closes the dialog when pressed (shadcn's
    /// `DialogClose asChild`): a button.
    pub button: Prop<Option<Slot>>,
}

/// shadcn's DialogClose: pressing its button closes the dialog.
#[component]
pub fn DialogClose(props: DialogCloseProps) -> impl IntoElement {
    view().child(close(props.button, "DialogClose"))
}

#[cfg(test)]
pub(crate) fn all_classes() -> SharedString {
    cn([OVERLAY, CONTENT, CLOSE, HEADER, FOOTER, TITLE, DESCRIPTION, "size-4"])
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Dialog>();
    registry.register::<DialogContent>();
    registry.register::<DialogHeader>();
    registry.register::<DialogFooter>();
    registry.register::<DialogTitle>();
    registry.register::<DialogDescription>();
    registry.register::<DialogClose>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let closes = crate::style::Style::ALL.map(super::close_classes);
        for classes in closes.iter().chain([&super::all_classes()]) {
            let unknown = crate::cn::unknown_classes(classes);
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }
}
