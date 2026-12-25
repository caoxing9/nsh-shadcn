//! A part telling its parent about itself.

use nsh_core::prelude::*;

/// Keeps `to`, a signal of the parent's context, at what `value` gives: how a
/// part tells the parent it is in about its props (a sidebar its `side`, a
/// dialog's title its text), where shadcn's CSS has `has-*` and `group-*`.
///
/// NSH's debug builds log a write in a component's body (an untracked one
/// too) and a tracked one in an effect as likely mistakes, in every app that
/// has the part. These are meant: hence an untracked write in an effect.
pub(crate) fn report<T: 'static>(to: Signal<T>, value: impl Fn() -> T + 'static) {
    effect(move || {
        let value = value();
        untracked(|| to.set(value));
    });
}

/// Counts this part in `count`, a signal of the parent's context, for as long
/// as the part is there.
pub(crate) fn report_presence(count: Signal<u32>) {
    effect(move || untracked(|| count.update(|n| *n += 1)));
    cleanup(move || count.update(|n| *n = n.saturating_sub(1)));
}
