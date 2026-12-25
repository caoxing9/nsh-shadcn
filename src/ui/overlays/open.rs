//! The open state an overlay's root shares with its parts (Radix's
//! `Dialog.Root` context): whether it is open, a request to open or close
//! it, and the title and description its parts register, which name the
//! modal for screen readers.

use std::rc::Rc;

use nsh_core::prelude::*;
use crate::report::report;

/// What the parts of a dialog, alert dialog, sheet or drawer find through
/// context: [`OpenContext::get`] and [`OpenContext::set`].
#[derive(Clone)]
pub(crate) struct OpenContext {
    get: Rc<dyn Fn() -> bool>,
    set: Rc<dyn Fn(bool)>,
    /// The title the `*Title` part shows: the modal's name.
    pub title: Signal<Option<SharedString>>,
    /// The text the `*Description` part shows: the modal's description.
    pub description: Signal<Option<SharedString>>,
}

impl OpenContext {
    /// The state of a root: controlled by `open` when the app sets it,
    /// else its own, starting at `default_open`. `changed` hears every
    /// request (the app follows it with `open`).
    pub fn new(
        open: Prop<Option<bool>>,
        default_open: Prop<bool>,
        changed: impl Fn(bool) + 'static,
    ) -> Self {
        let own = signal(default_open.get_untracked());
        let get = move || open.get().unwrap_or_else(|| own.get());
        let set = move |next: bool| {
            if untracked(get) == next {
                return;
            }
            if open.get_untracked().is_none() {
                own.set(next);
            }
            changed(next);
        };
        Self {
            get: Rc::new(get),
            set: Rc::new(set),
            title: signal(None),
            description: signal(None),
        }
    }

    /// The root's state, provided to what it makes from now on.
    pub fn provide(self) -> Self {
        provide_context(self.clone());
        self
    }

    /// The state of the nearest root: `part` names the part for the panic
    /// when there is none.
    pub fn of(part: &str) -> Self {
        use_context::<OpenContext>()
            .unwrap_or_else(|| panic!("{part} must be inside its root (Dialog, Sheet, …)"))
    }

    /// Whether it is open (tracked).
    pub fn get(&self) -> bool {
        (self.get)()
    }

    /// Asks to open or close it.
    pub fn set(&self, open: bool) {
        (self.set)(open)
    }

    /// A `*Title` part shows `title`: it names the modal while the part is
    /// there. The modal's content can outlive its root (an app that shows
    /// another page while it is open), whose slot is gone by then: the
    /// cleanups write it only while it is there.
    pub fn register_title(&self, title: impl Fn() -> Option<SharedString> + 'static) {
        let slot = self.title;
        report(slot, title);
        cleanup(move || {
            slot.try_set(None);
        });
    }

    /// A `*Description` part shows `description`.
    pub fn register_description(&self, description: impl Fn() -> Option<SharedString> + 'static) {
        let slot = self.description;
        report(slot, description);
        cleanup(move || {
            slot.try_set(None);
        });
    }
}

/// A root's trigger: the app's element in the slot, pressed to toggle the
/// root, with the expanded state screen readers hear (Radix's
/// `*.Trigger`, `asChild`).
pub(crate) fn trigger(slot: Prop<Option<Slot>>, state: OpenContext) -> AnyElement {
    slot.place(move |trigger| {
        let expanded = state.clone();
        let toggle = state.clone();
        trigger
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            })
            .on_press(move || toggle.set(!untracked(|| toggle.get())))
    })
}

/// A part that closes its root when the app's element in `slot` is
/// pressed (Radix's `*.Close`, `asChild`).
pub(crate) fn close(slot: Prop<Option<Slot>>, part: &str) -> AnyElement {
    let state = OpenContext::of(part);
    slot.place(move |button| {
        let state = state.clone();
        button.on_press(move || state.set(false))
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    use nsh_core::prelude::*;
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    use crate as ui;

    /// The test saw the modal: its page can go. A page that went after a
    /// while instead could be gone before a slow machine saw the modal.
    static SEEN: AtomicBool = AtomicBool::new(false);

    /// An open modal of each kind in turn, its page replaced while it is
    /// open.
    #[component]
    fn Leaving() -> impl IntoElement {
        let page = signal(0);
        // Once a modal opened and was seen, the page goes.
        let leave = move |open: bool| {
            if open {
                spawn(async move {
                    while !SEEN.swap(false, Ordering::Relaxed) {
                        timer(Duration::from_millis(50)).await;
                    }
                    page.update(|p| *p += 1);
                });
            }
        };
        view().child(dynamic(move || match page.get() {
            0 => ui::dialog()
                .trigger(ui::button("Open"))
                .on_open_change(move |open: &bool| leave(*open))
                .child(
                    ui::dialog_content()
                        .child(ui::dialog_title("Dialog title"))
                        .child(ui::dialog_description("Dialog description")),
                )
                .into_element(),
            1 => ui::alert_dialog()
                .trigger(ui::button("Open"))
                .on_open_change(move |open: &bool| leave(*open))
                .child(
                    ui::alert_dialog_content()
                        .child(ui::alert_dialog_media(ui::IconName::Check))
                        .child(ui::alert_dialog_title("Alert title"))
                        .child(ui::alert_dialog_description("Alert description")),
                )
                .into_element(),
            2 => ui::sheet()
                .trigger(ui::button("Open"))
                .on_open_change(move |open: &bool| leave(*open))
                .child(
                    ui::sheet_content()
                        .child(ui::sheet_title("Sheet title"))
                        .child(ui::sheet_description("Sheet description")),
                )
                .into_element(),
            3 => ui::drawer()
                .trigger(ui::button("Open"))
                .on_open_change(move |open: &bool| leave(*open))
                .child(
                    ui::drawer_content()
                        .child(ui::drawer_title("Drawer title"))
                        .child(ui::drawer_description("Drawer description")),
                )
                .into_element(),
            _ => text("Another page").into_element(),
        }))
    }

    // A panic in a cleanup is caught and logged natively, but ends a web
    // app: count those of this crate's overlays.
    #[test]
    fn a_page_with_an_open_modal_can_go() {
        static PANICS: AtomicUsize = AtomicUsize::new(0);
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if info.location().is_some_and(|at| at.file().contains("overlays")) {
                PANICS.fetch_add(1, Ordering::Relaxed);
            }
            report(info);
        }));
        let mut app = Headless::start(EngineConfig::new(windowed_root::<Leaving>())).unwrap();
        for title in ["Dialog title", "Alert title", "Sheet title", "Drawer title"] {
            app.wait_for("Open").unwrap();
            app.press("Open").unwrap();
            app.wait_for(title).unwrap();
            SEEN.store(true, Ordering::Relaxed);
            app.wait_for_gone(title, Duration::from_secs(3)).unwrap();
        }
        app.wait_for("Another page").unwrap();
        assert_eq!(PANICS.load(Ordering::Relaxed), 0);
    }
}
