//! What shadcn's three menus share: `dropdown-menu.tsx`, `context-menu.tsx`
//! and `menubar.tsx` draw their items, labels, separators, shortcuts and
//! submenus with (almost) the same classes. Each family file has its own
//! components (`DropdownMenuItem`, `ContextMenuItem`, `MenubarItem`, …);
//! they draw with the class strings below, picked by [`Kind`] where the
//! three sources differ. Only the dropdown menu's follow the app's
//! [`Style`]; the two others keep New York's.
//!
//! Changes from shadcn's classes, for all three menus:
//!
//! - `data-[highlighted]:` is `focus:`: nsh-base's menus move the keyboard
//!   focus to the item under the pointer or the keys, so the highlighted
//!   item is the focused one.
//! - `data-[disabled]:` is `disabled:`; `data-[inset]:pl-8` and
//!   `data-[variant=destructive]:…` are appended while the `inset` and
//!   `variant` props say so.
//! - `[&_svg]:…` (an icon's size and muted color) is the `icon` prop's.
//! - The content's `p-1` is on a view around the items instead of the
//!   popup: nsh-base puts the items in a scroll view inside the popup, which
//!   would clip a separator's `-mx-1` at the popup's padding.
//! - `max-h-(--radix-…-available-height)`, `overflow-*` and
//!   `origin-(--radix-…)` are nsh-base's: the popup is held to the room on
//!   its side and its items scroll.
//! - `animate-in fade-in-0 zoom-in-95 slide-in-from-*-2` /
//!   `animate-out fade-out-0 zoom-out-95` are nsh-base's popup
//!   transitions, as the overlays family draws them: the popup starts as
//!   `opacity-0 scale-95` moved 8 points toward its trigger (the side it
//!   is asked to go on; nsh-base may flip it where there is no room) and
//!   ends as `opacity-0 scale-95`, with `transition duration-150` on CSS's
//!   `ease` (tw-animate's) scaling about the side of the trigger
//!   (`origin-*`, for Radix's `origin-(--radix-…-transform-origin)`). A
//!   submenu's popup takes its menu's looks (nsh-base), so it comes in
//!   from its menu's side rather than from the left.
//! - `data-[state=open]:` on a submenu's trigger follows the submenu's
//!   open state, which nsh-base reports (`onOpenChange`): nsh-base gives
//!   its `aria-expanded` and keyboard focus to a node around the trigger a
//!   Rust component fills, so `focus:` cannot reach the trigger's own view.
//! - On a phone nsh-base shows a menu as a sheet at the bottom: there the
//!   content spans the screen over a dimmed backdrop, clear of the home
//!   indicator, and its rows are 44 points tall. Select, Combobox and
//!   Native Select do the same on every touch screen.

use nsh_base::{MenuItemElement, MenuSeparatorElement, SelectEntry, menu_item, menu_separator};
use nsh_core::element::{ImageSrc, Svg};
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::icon::{IconName, IconSource, icon};
use crate::style::{MenuColor, Part, Style, data};
use crate::touch;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Dropdown,
    Context,
    Menubar,
}

impl Kind {
    fn style(self) -> Style {
        match self {
            Kind::Dropdown => Style::current(),
            Kind::Context | Kind::Menubar => Style::NewYork,
        }
    }

    fn styled(
        self,
        new_york: &'static str,
        part: &'static Part,
    ) -> impl Fn() -> Option<SharedString> + Clone + 'static {
        move || Some(self.style().of(new_york, part).into())
    }
}

/// How a menu item looks: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MenuItemVariant {
    /// The text color.
    #[default]
    Default,
    /// A destructive action, in the destructive color.
    Destructive,
}

pub(crate) const CONTENT: &str = "z-50 min-w-[8rem] rounded-md border border-border bg-popover \
    text-popover-foreground shadow-md";

pub(crate) const MENUBAR_CONTENT: &str = "z-50 min-w-[12rem] rounded-md border border-border \
    bg-popover text-popover-foreground shadow-md";

pub(crate) const PRESENCE: &str = "opacity-0 scale-95";

pub(crate) fn motion(side: Option<Placement>) -> &'static str {
    match side {
        Some(Placement::Bottom) => "transition duration-150 ease-[cubic-bezier(0.25,0.1,0.25,1)] origin-top",
        Some(Placement::Top) => "transition duration-150 ease-[cubic-bezier(0.25,0.1,0.25,1)] origin-bottom",
        Some(Placement::Left) => "transition duration-150 ease-[cubic-bezier(0.25,0.1,0.25,1)] origin-right",
        Some(Placement::Right) => "transition duration-150 ease-[cubic-bezier(0.25,0.1,0.25,1)] origin-left",
        _ => "transition duration-150 ease-[cubic-bezier(0.25,0.1,0.25,1)]",
    }
}

pub(crate) fn starting(side: Option<Placement>) -> &'static str {
    match side {
        Some(Placement::Bottom) => "opacity-0 scale-95 -translate-y-2",
        Some(Placement::Top) => "opacity-0 scale-95 translate-y-2",
        Some(Placement::Left) => "opacity-0 scale-95 translate-x-2",
        Some(Placement::Right) => "opacity-0 scale-95 -translate-x-2",
        _ => PRESENCE,
    }
}

pub(crate) const ITEMS: &str = "p-1";
const SHEET_ITEMS: &str = "w-full min-w-0 max-w-full";

const ITEM: &str = "relative flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm \
    outline-hidden select-none focus:bg-accent focus:text-accent-foreground \
    disabled:pointer-events-none disabled:opacity-50";

const ITEM_DESTRUCTIVE: &str = "text-destructive focus:bg-destructive/10 focus:text-destructive \
    dark:focus:bg-destructive/20";

const INSET: &str = "pl-8";

const CHECKABLE: &str = "relative flex cursor-default items-center gap-2 rounded-sm py-1.5 pr-2 \
    pl-8 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground \
    disabled:pointer-events-none disabled:opacity-50";

const MENUBAR_CHECKABLE: &str = "relative flex cursor-default items-center gap-2 rounded-xs py-1.5 \
    pr-2 pl-8 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground \
    disabled:pointer-events-none disabled:opacity-50";

const INDICATOR: &str = "pointer-events-none absolute left-2 flex size-3.5 items-center \
    justify-center opacity-0 checked:opacity-100";

const LABEL: &str = "px-2 py-1.5 text-sm font-medium";
const CONTEXT_LABEL: &str = "px-2 py-1.5 text-sm font-medium text-foreground";

const SEPARATOR: &str = "-mx-1 my-1 h-px bg-border";

const SHORTCUT: &str = "ml-auto text-xs tracking-widest text-muted-foreground";

const SUB_TRIGGER: &str = "flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm \
    outline-hidden select-none focus:bg-accent focus:text-accent-foreground";
const CONTEXT_SUB_TRIGGER: &str = "flex cursor-default items-center rounded-sm px-2 py-1.5 text-sm \
    outline-hidden select-none focus:bg-accent focus:text-accent-foreground";
const MENUBAR_SUB_TRIGGER: &str = "flex cursor-default items-center rounded-sm px-2 py-1.5 text-sm \
    outline-none select-none focus:bg-accent focus:text-accent-foreground";

const SUB_TRIGGER_OPEN: &str = "bg-accent text-accent-foreground";

const ICON: &str = "size-4 text-muted-foreground";
const ICON_DESTRUCTIVE: &str = "size-4 text-destructive";

fn inset_classes(style: Style, inset: bool) -> &'static str {
    if inset { style.of(INSET, &data::DROPDOWN_INSET) } else { "" }
}

pub(crate) fn item_classes(style: Style, inset: bool, variant: MenuItemVariant) -> SharedString {
    cn([
        style.of(ITEM, &data::DROPDOWN_ITEM),
        inset_classes(style, inset),
        if variant == MenuItemVariant::Destructive {
            style.of(ITEM_DESTRUCTIVE, &data::DROPDOWN_ITEM_DESTRUCTIVE)
        } else {
            ""
        },
    ])
}

pub(crate) fn checkable_classes(style: Style, kind: Kind) -> &'static str {
    let new_york = match kind {
        Kind::Menubar => MENUBAR_CHECKABLE,
        Kind::Dropdown | Kind::Context => CHECKABLE,
    };
    style.of(new_york, &data::DROPDOWN_CHECKABLE)
}

pub(crate) fn label_classes(style: Style, kind: Kind, inset: bool) -> SharedString {
    let base = match kind {
        Kind::Context => CONTEXT_LABEL,
        Kind::Dropdown | Kind::Menubar => LABEL,
    };
    cn([style.of(base, &data::DROPDOWN_LABEL), inset_classes(style, inset)])
}

pub(crate) fn sub_trigger_classes(style: Style, kind: Kind, inset: bool, open: bool) -> SharedString {
    let base = match kind {
        Kind::Dropdown => SUB_TRIGGER,
        Kind::Context => CONTEXT_SUB_TRIGGER,
        Kind::Menubar => MENUBAR_SUB_TRIGGER,
    };
    cn([
        style.of(base, &data::DROPDOWN_SUB_TRIGGER),
        inset_classes(style, inset),
        if open { style.of(SUB_TRIGGER_OPEN, &data::DROPDOWN_SUB_TRIGGER_OPEN) } else { "" },
    ])
}

pub(crate) fn sub_chevron_classes(style: Style, kind: Kind) -> SharedString {
    let new_york = match kind {
        Kind::Menubar => "h-4 w-4",
        Kind::Dropdown | Kind::Context => "size-4 text-muted-foreground",
    };
    cn(["ml-auto", style.of(new_york, &data::DROPDOWN_GLYPH)])
}

pub(crate) fn item(
    kind: Kind,
    disabled: Prop<bool>,
    inset: Prop<bool>,
    variant: Prop<MenuItemVariant>,
    icon_name: Prop<IconSource>,
    label: Prop<Option<SharedString>>,
    children: Prop<Children>,
) -> MenuItemElement {
    menu_item()
        .disabled(disabled)
        .app_class(move || {
            Some(touch::item_or_sheet_item(
                touch::menu_is_sheet(),
                &cn([
                    item_classes(kind.style(), inset.get(), variant.get()).as_ref(),
                    MenuColor::current().item(),
                    match variant.get() {
                        MenuItemVariant::Destructive => MenuColor::current().item_destructive(),
                        _ => "",
                    },
                ]),
            ))
        })
        .child(dynamic(move || {
            icon_name.get().map(|name| {
                let destructive = variant.get() == MenuItemVariant::Destructive;
                let class = if destructive { ICON_DESTRUCTIVE } else { ICON };
                icon(name)
                    .app_class(move || {
                        Some(cn([
                            kind.style().of(class, &data::DROPDOWN_GLYPH),
                            if destructive { MenuColor::current().glyph_destructive() } else { "" },
                        ]))
                    })
                    .into_element()
            })
        }))
        .child(dynamic(move || label.get().map(|label| text(label).into_element())))
        .child(children)
}

pub(crate) const ITEM_RENDERED: &str = "min-w-0 flex-1";

pub(crate) fn item_content(
    renderer: Prop<Option<Renderer<SelectEntry>>>,
    entry: &SelectEntry,
    title_class: impl Fn() -> Option<SharedString> + 'static,
) -> AnyElement {
    match renderer.get() {
        Some(renderer) => renderer
            .render(format!("item:{}", entry.index), entry.clone())
            .app_class(ITEM_RENDERED)
            .into_element(),
        None => text(entry.title.clone()).app_class(title_class).into_element(),
    }
}

pub(crate) fn checkbox_item(
    kind: Kind,
    checked: Prop<bool>,
    disabled: Prop<bool>,
    label: Prop<Option<SharedString>>,
    children: Prop<Children>,
) -> MenuItemElement {
    menu_item()
        .checked(move || Some(checked.get()))
        .disabled(disabled)
        .indicator_class(kind.styled(INDICATOR, &data::DROPDOWN_INDICATOR))
        .indicator(icon(IconName::Check).app_class(kind.styled("size-4", &data::DROPDOWN_GLYPH)))
        .app_class(move || {
            Some(touch::item_or_sheet_item(
                touch::menu_is_sheet(),
                &cn([checkable_classes(kind.style(), kind), MenuColor::current().item()]),
            ))
        })
        .child(dynamic(move || label.get().map(|label| text(label).into_element())))
        .child(children)
}

pub(crate) fn radio_item(
    kind: Kind,
    checked: Prop<bool>,
    disabled: Prop<bool>,
    label: Prop<Option<SharedString>>,
    children: Prop<Children>,
) -> MenuItemElement {
    menu_item()
        .role(Some(AccessibilityRole::MenuItemRadio))
        .checked(move || Some(checked.get()))
        .disabled(disabled)
        .indicator_class(kind.styled(INDICATOR, &data::DROPDOWN_INDICATOR))
        .indicator(dynamic(move || {
            let style = kind.style();
            Some(if style.is_new_york() {
                dot().app_class(Some(SharedString::from("size-2"))).into_element()
            } else {
                icon(IconName::Check)
                    .app_class(Some(SharedString::from(style.of("", &data::DROPDOWN_GLYPH))))
                    .into_element()
            })
        }))
        .app_class(move || {
            Some(touch::item_or_sheet_item(
                touch::menu_is_sheet(),
                &cn([checkable_classes(kind.style(), kind), MenuColor::current().item()]),
            ))
        })
        .child(dynamic(move || label.get().map(|label| text(label).into_element())))
        .child(children)
}

pub(crate) fn dot() -> Svg {
    let markup = IconName::Circle
        .svg_markup()
        .replacen(r#"fill="none""#, r#"fill="currentColor""#, 1);
    svg(ImageSrc::svg_markup(&markup))
        .size(px(8.0))
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
}

pub(crate) fn label(kind: Kind, inset: Prop<bool>, label: Prop<SharedString>) -> Text {
    text(label).app_class(move || Some(label_classes(kind.style(), kind, inset.get())))
}

pub(crate) fn label_view(
    kind: Kind,
    inset: Prop<bool>,
    label: Prop<SharedString>,
    children: Prop<Children>,
) -> View {
    view()
        .app_class(move || Some(label_classes(kind.style(), kind, inset.get())))
        .child(dynamic(move || {
            let label = label.get();
            (!label.is_empty()).then(|| text(label).into_element())
        }))
        .child(children)
}

pub(crate) fn separator(kind: Kind) -> MenuSeparatorElement {
    menu_separator().app_class(move || {
        Some(cn([
            kind.style().of(SEPARATOR, &data::DROPDOWN_SEPARATOR),
            MenuColor::current().separator(),
        ]))
    })
}

pub(crate) fn shortcut(kind: Kind, keys: Prop<SharedString>) -> Text {
    text(keys).app_class(kind.styled(SHORTCUT, &data::DROPDOWN_SHORTCUT))
}

pub(crate) fn sub(
    kind: Kind,
    label: Prop<SharedString>,
    inset: Prop<bool>,
    disabled: Prop<bool>,
    content_class: Prop<Option<SharedString>>,
    children: Prop<Children>,
) -> AnyElement {
    let open = signal(false);
    nsh_base::submenu()
        .disabled(disabled)
        .on_open_change(move |e: &nsh_base::SubmenuEvent| {
            let nsh_base::SubmenuEvent::OpenChange(now, _) = e;
            open.set(*now);
        })
        .trigger(
            view()
                .app_class(move || {
                    Some(touch::item_or_sheet_item(
                        touch::menu_is_sheet(),
                        &cn([
                            sub_trigger_classes(kind.style(), kind, inset.get(), open.get()).as_ref(),
                            MenuColor::current().item(),
                            if open.get() { MenuColor::current().sub_trigger_open() } else { "" },
                        ]),
                    ))
                })
                .child(text(label))
                .child(
                    icon(IconName::ChevronRight)
                        .app_class(move || Some(sub_chevron_classes(kind.style(), kind))),
                ),
        )
        .child(items_view(kind, content_class, children))
        .into_element()
}

pub(crate) fn items_view(
    kind: Kind,
    class: Prop<Option<SharedString>>,
    children: Prop<Children>,
) -> View {
    view()
        .app_class(move || {
            Some(cn([
                kind.style().of(ITEMS, &data::DROPDOWN_ITEMS),
                class.get().as_deref().unwrap_or(""),
                if touch::menu_is_sheet() { SHEET_ITEMS } else { "" },
            ]))
        })
        .child(children)
}

pub(crate) fn dropdown_content_classes(
    side: Option<Placement>,
    class: Option<SharedString>,
) -> SharedString {
    menu_content_classes(Style::current().of(CONTENT, &data::DROPDOWN_CONTENT), motion(side), class)
}

pub(crate) fn menu_content_classes(
    base: &str,
    motion: &str,
    class: Option<SharedString>,
) -> SharedString {
    content_classes(&cn([base, MenuColor::current().content()]), motion, class)
}

pub(crate) fn content_classes(base: &str, motion: &str, class: Option<SharedString>) -> SharedString {
    cn([base, motion, class.as_deref().unwrap_or("")])
}

#[cfg(test)]
pub(crate) fn all_classes() -> Vec<String> {
    let mut all = vec![
        CONTENT.to_owned(),
        MENUBAR_CONTENT.to_owned(),
        PRESENCE.to_owned(),
        ITEMS.to_owned(),
        SHEET_ITEMS.to_owned(),
        INDICATOR.to_owned(),
        SEPARATOR.to_owned(),
        SHORTCUT.to_owned(),
        ICON.to_owned(),
        ICON_DESTRUCTIVE.to_owned(),
        "size-2".to_owned(),
    ];
    for side in [None, Some(Placement::Top), Some(Placement::Bottom), Some(Placement::Left), Some(Placement::Right)] {
        all.push(motion(side).to_owned());
        all.push(starting(side).to_owned());
    }
    let new_york = [Kind::Context, Kind::Menubar].map(|kind| (Style::NewYork, kind));
    for (style, kind) in Style::ALL.map(|style| (style, Kind::Dropdown)).into_iter().chain(new_york) {
        all.push(checkable_classes(style, kind).to_owned());
        all.push(sub_chevron_classes(style, kind).to_string());
        for inset in [false, true] {
            all.push(label_classes(style, kind, inset).to_string());
            for open in [false, true] {
                all.push(sub_trigger_classes(style, kind, inset, open).to_string());
            }
            for variant in [MenuItemVariant::Default, MenuItemVariant::Destructive] {
                all.push(item_classes(style, inset, variant).to_string());
            }
        }
    }
    all
}

#[cfg(test)]
pub(crate) fn assert_known(classes: impl IntoIterator<Item = String>) {
    let mut unknown = Vec::new();
    for class in classes {
        for class in crate::cn::unknown_classes(&class) {
            if !unknown.contains(&class) {
                unknown.push(class);
            }
        }
    }
    assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        super::assert_known(super::all_classes());
    }
}
