//! A value that is the app's when it passes one and the component's own
//! otherwise: React's controlled / uncontrolled props (`checked` and
//! `defaultChecked`), which Radix's primitives take and `nsh_base`'s
//! controls leave to the app.

use nsh_core::prelude::*;

pub(crate) struct Controllable<T: 'static> {
    controlled: Prop<Option<T>>,
    own: Signal<T>,
}

impl<T: 'static> Clone for Controllable<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Controllable<T> {}

impl<T: Clone + PartialEq + 'static> Controllable<T> {
    pub(crate) fn new(controlled: Prop<Option<T>>, default: T) -> Self {
        Self {
            controlled,
            own: signal(default),
        }
    }

    pub(crate) fn get(self) -> T {
        self.controlled.get().unwrap_or_else(|| self.own.get())
    }

    pub(crate) fn get_untracked(self) -> T {
        self.controlled
            .get_untracked()
            .unwrap_or_else(|| self.own.get_untracked())
    }

    pub(crate) fn set(self, value: T) {
        if self.controlled.get_untracked().is_none() {
            self.own.set(value);
        }
    }
}
