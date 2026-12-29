//! What the components do differently on a touch screen, where shadcn's
//! sizes stay as they are and only the area that takes the finger grows.

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;

pub(crate) const SHEET_BACKDROP: &str = "bg-black/50";

const CONTROL_SLOP: f32 = 10.0;
const CORNER_BUTTON_SLOP: f32 = 14.0;

const SHEET_ITEM: &str = "min-h-11";

const SHEET: &str = "w-full rounded-t-lg border-t border-border bg-popover text-popover-foreground \
    shadow-lg pb-[env(safe-area-inset-bottom)]";

pub(crate) fn control_slop() -> EdgeInsets {
    slop(CONTROL_SLOP)
}

pub(crate) fn corner_button_slop() -> EdgeInsets {
    slop(CORNER_BUTTON_SLOP)
}

fn slop(points: f32) -> EdgeInsets {
    if is_desktop() {
        EdgeInsets::default()
    } else {
        EdgeInsets::all(Points(points))
    }
}

pub(crate) fn menu_is_sheet() -> bool {
    if is_desktop() {
        return false;
    }
    let ios = os() == Os::Ios
        && !is_catalyst()
        && (idiom() == Idiom::Pad || vertical_size_class() == SizeClass::Regular);
    let tablet = idiom() == Idiom::Pad && (os() == Os::Android || os() == Os::Web);
    !((ios || tablet) && horizontal_size_class() == SizeClass::Regular)
}

pub(crate) fn list_is_sheet() -> bool {
    !is_desktop()
}

pub(crate) fn popup_or_sheet(sheet: bool, popup: impl FnOnce() -> SharedString) -> SharedString {
    if sheet { SharedString::from(SHEET) } else { popup() }
}

pub(crate) fn item_or_sheet_item(sheet: bool, item: &str) -> SharedString {
    crate::cn::cn([item, if sheet { SHEET_ITEM } else { "" }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&format!("{SHEET} {SHEET_ITEM} {SHEET_BACKDROP}"));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn a_popup_keeps_its_own_classes_off_a_sheet() {
        assert_eq!(&*popup_or_sheet(false, || SharedString::from("w-56")), "w-56");
        assert_eq!(&*popup_or_sheet(true, || SharedString::from("w-56")), SHEET);
        assert_eq!(&*item_or_sheet_item(false, "px-2"), "px-2");
    }
}
