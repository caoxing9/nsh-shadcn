//! A part telling its parent about itself.

use nsh_core::prelude::*;

pub(crate) fn report<T: 'static>(to: Signal<T>, value: impl Fn() -> T + 'static) {
    effect(move || {
        let value = value();
        untracked(|| to.set(value));
    });
}

pub(crate) fn report_presence(count: Signal<u32>) {
    effect(move || untracked(|| count.update(|n| *n += 1)));
    cleanup(move || count.update(|n| *n = n.saturating_sub(1)));
}
