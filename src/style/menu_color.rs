//! shadcn's `menuColor`: whether menus and lists of choices are a solid panel
//! or a translucent one, over a blur of what is behind it.
//!
//! The classes are shadcn's `cn-menu-translucent`
//! (`registry/styles/style-<name>.css`), except:
//!
//! - `before:backdrop-blur-2xl before:backdrop-saturate-150` are on the popup
//!   itself: NSH has no `before:`, which shadcn uses to keep the blur off the
//!   popup's own stacking context.
//! - `**:data-[slot$=-item]:focus:…` and the like, which reach the parts from
//!   the popup, are each part's own classes.
//! - `animate-none!` is left out: NSH draws the blur through the popup's
//!   transition.

use std::sync::atomic::{AtomicU8, Ordering};

use nsh_core::platform::Os;
use nsh_core::prelude::*;

const CONTENT: &str = "bg-popover/70 backdrop-blur-2xl backdrop-saturate-150";
const ITEM: &str = "focus:bg-foreground/10 dark:focus:bg-foreground/10";
const ITEM_DESTRUCTIVE: &str = "text-accent-foreground focus:text-accent-foreground";
const GLYPH_DESTRUCTIVE: &str = "text-accent-foreground";
const SUB_TRIGGER_OPEN: &str = "bg-foreground/10";
const SEPARATOR: &str = "bg-foreground/5";

/// How the panel of a menu is filled: shadcn's `menuColor`, over any
/// [`Style`](super::Style).
///
/// Dropdown Menu, Context Menu, Menubar, Select and Combobox follow it. On
/// Linux, where NSH draws no blur, and as a sheet on a phone they stay solid.
///
/// ```ignore
/// use nsh_shadcn::style::MenuColor;
///
/// MenuColor::Translucent.apply();
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum MenuColor {
    /// `default`: the solid `popover` color.
    #[default]
    Default,
    /// `default-translucent`: frosted glass, tinted with the `popover` color.
    #[prop(alias = "default-translucent")]
    Translucent,
}

static LAST_APPLIED: AtomicU8 = AtomicU8::new(0);

impl MenuColor {
    /// Every menu color.
    pub const ALL: [MenuColor; 2] = [MenuColor::Default, MenuColor::Translucent];

    /// The menu color the components are drawn in. A binding that reads it
    /// follows it.
    pub fn current() -> Self {
        match try_global::<MenuColor>() {
            Some(color) => color.get(),
            None => Self::ALL[usize::from(LAST_APPLIED.load(Ordering::Relaxed))],
        }
    }

    /// Draws the menus in this color from now on.
    pub fn apply(self) {
        self.remember();
        if let Some(color) = try_global::<MenuColor>()
            && color.get_untracked() != self
        {
            Owner::detached().run(|| color.set(self));
        }
    }

    pub(super) fn remember(self) {
        LAST_APPLIED.store(self as u8, Ordering::Relaxed);
    }

    fn when_translucent(self, classes: &'static str) -> &'static str {
        if self == MenuColor::Translucent && os() != Os::Linux { classes } else { "" }
    }

    pub(crate) fn content(self) -> &'static str {
        self.when_translucent(CONTENT)
    }

    pub(crate) fn item(self) -> &'static str {
        self.when_translucent(ITEM)
    }

    pub(crate) fn item_destructive(self) -> &'static str {
        self.when_translucent(ITEM_DESTRUCTIVE)
    }

    pub(crate) fn glyph_destructive(self) -> &'static str {
        self.when_translucent(GLYPH_DESTRUCTIVE)
    }

    pub(crate) fn sub_trigger_open(self) -> &'static str {
        self.when_translucent(SUB_TRIGGER_OPEN)
    }

    pub(crate) fn separator(self) -> &'static str {
        self.when_translucent(SEPARATOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        for classes in [CONTENT, ITEM, ITEM_DESTRUCTIVE, GLYPH_DESTRUCTIVE, SUB_TRIGGER_OPEN, SEPARATOR] {
            let unknown = crate::cn::unknown_classes(classes);
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }

    #[test]
    fn a_solid_menu_adds_no_class() {
        assert_eq!(MenuColor::default(), MenuColor::Default);
        assert_eq!(MenuColor::Default.content(), "");
        assert_eq!(MenuColor::Default.item(), "");
    }
}
