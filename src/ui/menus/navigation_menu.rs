//! [`NavigationMenu`] and its parts, after shadcn/ui's
//! `navigation-menu.tsx` (new-york-v4). nsh-base has no navigation menu:
//! each item's content is nsh-base's `Popover` (a press outside or Escape
//! closes it), opened as Radix opens it: when the pointer rested 200 ms on
//! its trigger, at once when another content is open (or was within 300
//! ms), or by a press; it closes 150 ms after the pointer left the trigger
//! and the content, or as a link in it is chosen.
//!
//! Changes from shadcn's classes and behavior:
//!
//! - `viewport` (default true): every content shows in one place, under the
//!   menu's start, as in shadcn's `NavigationMenuViewport`; `false`: each
//!   under its own trigger (what shadcn's demo uses on the desktop). The
//!   viewport is no element of its own: each content is a popup with the
//!   viewport's look, so from one to the next they cross-fade, and the size
//!   changes at once (NSH's transitions do not animate layout) where Radix
//!   animates it and slides the contents (`data-[motion=…]`).
//! - `NavigationMenuIndicator` goes in the list, as in Radix, and moves to
//!   the open item at once.
//! - `NavigationMenuItem` draws its `NavigationMenuTrigger` from its
//!   `label` and takes its `NavigationMenuContent` as children
//!   (`content_class` is the content's `className`); an item without a
//!   `label` places its children as they are (a `NavigationMenuLink`).
//! - `data-[state=open]:` on the trigger, and `group-data-[state=open]:` on
//!   its chevron, follow the popover's open state, which nsh-base reports
//!   (`onOpenChange`): nsh-base gives the trigger's states to a node around
//!   the view a Rust component fills the trigger with, so the trigger's own
//!   `focus:` and `focus-visible:` classes are not drawn either.
//! - The content's `group-data-[viewport=false]/navigation-menu:…` classes
//!   are the popover's own; `top-full mt-1.5` is its offset of 6 below the
//!   trigger, `md:absolute md:w-auto top-0 left-0 w-full` is nsh-base's
//!   placement; `**:data-[slot=navigation-menu-link]:focus:…` (no
//!   descendant selectors) is left out. The `fade-in-0 zoom-in-95` entrance
//!   and exit are nsh-base's popup transitions (`menu_common.rs`).
//! - The root's `max-w-max flex-1` (grow, but no wider than the items)
//!   is left out, which leaves it as wide as its items: NSH has no
//!   `max-w-max`.
//! - `list-none` (a `<ul>`'s bullets) and `outline-1` are left out: NSH
//!   has no list markers, and its focus ring is the `ring` classes.
//!   `transition-[color,box-shadow]` is `transition`.
//! - `NavigationMenuLink`'s `data-[active=true]:` is the `active` prop's;
//!   `[&_svg]:…` is the app's icon's own class (`size-4
//!   text-muted-foreground`).

use std::time::Duration;

use nsh_base::{PopoverEvent, popover};
use nsh_core::prelude::*;

use super::menu_common;
use crate::cn::cn;
use crate::icon::{IconName, icon};

const ROOT: &str = "group/navigation-menu relative flex items-center justify-center";

const LIST: &str = "group flex flex-1 items-center justify-center gap-1";

const ITEM: &str = "relative";

/// shadcn's `navigationMenuTriggerStyle()`: a trigger's look, for a link
/// laid out among the triggers (`NavigationMenuLink`'s `class`).
pub const NAVIGATION_MENU_TRIGGER_STYLE: &str = "group inline-flex h-9 w-max items-center \
    justify-center rounded-md bg-background px-4 py-2 text-sm font-medium transition outline-none \
    hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground \
    focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none \
    disabled:opacity-50";

/// `data-[state=open]:…` of the trigger.
const TRIGGER_OPEN: &str = "bg-accent/50 text-accent-foreground hover:bg-accent focus:bg-accent";

const CHEVRON: &str = "relative top-[1px] ml-1 size-3 transition duration-300";
/// `group-data-[state=open]:rotate-180`.
const CHEVRON_OPEN: &str = "rotate-180";

const CONTENT: &str = "p-2 pr-2.5 overflow-hidden rounded-md border border-border bg-popover \
    text-popover-foreground shadow";

/// The content's `duration-200`, over the popup transition's 150 ms.
const DURATION: &str = "duration-200";

const LINK: &str = "flex flex-col gap-1 rounded-sm p-2 text-sm transition-all outline-none \
    hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground \
    focus-visible:ring-[3px] focus-visible:ring-ring/50";

/// `data-[active=true]:…` of a link.
const LINK_ACTIVE: &str = "bg-accent/50 text-accent-foreground hover:bg-accent focus:bg-accent";

/// Over the popup's own padding (`p-2 pr-2.5`), so the pointer on it is on
/// the content.
const HOVER: &str = "-m-2 -mr-2.5 p-2 pr-2.5";

/// The first content's entrance in the shared viewport (`zoom-in-90`), and
/// that of one that takes another's place.
const VIEWPORT_STARTING: &str = "opacity-0 scale-90";
const VIEWPORT_NEXT: &str = "opacity-0";

const INDICATOR: &str = "absolute top-full z-[1] flex h-1.5 items-end justify-center overflow-hidden \
    transition-opacity";
const INDICATOR_ARROW: &str =
    "relative top-[60%] h-2 w-2 rotate-45 rounded-tl-sm bg-border shadow-md";

/// Radix's `delayDuration`: the pointer's rest on a trigger before its
/// content opens.
const OPEN_DELAY: Duration = Duration::from_millis(200);
/// How long after the pointer left the trigger and the content it closes.
const CLOSE_DELAY: Duration = Duration::from_millis(150);
/// Radix's `skipDelayDuration`: how long after a content closed the next
/// one opens at once.
const SKIP_DELAY: Duration = Duration::from_millis(300);

/// What a menu's items share: which one is open, and the pointer's timers.
#[derive(Clone, Copy)]
struct MenuContext {
    /// The item whose content is open.
    active: Signal<Option<u32>>,
    /// The content that opens takes another's place.
    switching: Signal<bool>,
    /// Where each item is in the list: its left edge and its width.
    frames: Signal<Vec<(Points, Points)>>,
    viewport: Memo<bool>,
    root: ElementRef,
    ids: Stored<u32>,
    /// A content is open or was a moment ago: the next opens at once.
    warm: Stored<bool>,
    /// The pending open or close.
    pending: Stored<Option<Spawned<()>>>,
    cooling: Stored<Option<Spawned<()>>>,
}

impl MenuContext {
    /// The menu around a part; one of its own for a part outside any.
    fn of() -> Self {
        use_context::<MenuContext>().unwrap_or_else(|| MenuContext::new(|| false))
    }

    fn new(viewport: impl Fn() -> bool + 'static) -> Self {
        Self {
            active: signal(None),
            switching: signal(false),
            frames: signal(Vec::new()),
            viewport: computed(viewport),
            root: element_ref(),
            ids: stored(0),
            warm: stored(false),
            pending: stored(None),
            cooling: stored(None),
        }
    }

    /// A new item's id, its place in `frames`.
    fn id(self) -> u32 {
        self.ids.with(|n| {
            *n += 1;
            *n - 1
        })
    }

    /// Item `id` was laid out at `at`.
    fn place(self, id: u32, at: Bounds<Points>) {
        self.frames.update(|frames| {
            let id = id as usize;
            if frames.len() <= id {
                frames.resize(id + 1, Default::default());
            }
            frames[id] = (at.origin.x, at.size.width);
        });
    }

    fn stop(slot: Stored<Option<Spawned<()>>>) {
        if let Some(task) = slot.replace(None) {
            task.cancel();
        }
    }

    /// Opens `next`'s content (none: closes the open one) now.
    fn set(self, next: Option<u32>) {
        Self::stop(self.pending);
        let now = self.active.get_untracked();
        if now == next {
            return;
        }
        Self::stop(self.cooling);
        if next.is_some() {
            self.warm.replace(true);
        } else {
            let warm = self.warm;
            let task = set_timeout(SKIP_DELAY, move || {
                warm.replace(false);
            });
            self.cooling.replace(Some(task));
        }
        self.switching.set(now.is_some() && next.is_some());
        self.active.set(next);
    }

    /// The pointer came on item `id`'s trigger.
    fn enter_trigger(self, id: u32) {
        Self::stop(self.pending);
        if self.active.get_untracked() == Some(id) {
            return;
        }
        if self.warm.with(|warm| *warm) {
            self.set(Some(id));
        } else {
            let task = set_timeout(OPEN_DELAY, move || self.set(Some(id)));
            self.pending.replace(Some(task));
        }
    }

    /// The pointer came on the open content.
    fn enter_content(self) {
        Self::stop(self.pending);
    }

    /// The pointer left a trigger or the content.
    fn leave(self) {
        Self::stop(self.pending);
        if self.active.get_untracked().is_some() {
            let task = set_timeout(CLOSE_DELAY, move || self.set(None));
            self.pending.replace(Some(task));
        }
    }
}

/// The props of [`NavigationMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuProps {
    /// Every content shows in one place, under the menu's start (default
    /// true); `false`: each under its own trigger.
    #[prop(default = true)]
    pub viewport: Prop<bool>,
    /// Its list (`NavigationMenuList`).
    pub children: Prop<Children>,
}

/// shadcn's NavigationMenu: links and menus of links, for a site's
/// navigation.
#[component]
pub fn NavigationMenu(props: NavigationMenuProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let _ = cx;
    let menu = MenuContext::new(move || props.viewport.get());
    provide_context(menu);
    view()
        .element_ref(&menu.root)
        .role(AccessibilityRole::Navigation)
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// The props of [`NavigationMenuList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuListProps {
    /// Its items (`NavigationMenuItem`).
    pub children: Prop<Children>,
}

/// shadcn's NavigationMenuList: the row of items.
#[component]
pub fn NavigationMenuList(props: NavigationMenuListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let _ = cx;
    view()
        .role(AccessibilityRole::Menubar)
        .app_class(Some(SharedString::from(LIST)))
        .child(props.children)
}

/// The props of [`NavigationMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuItemProps {
    /// `NavigationMenuTrigger`'s text; without it the children are the
    /// item (a link).
    pub label: Prop<Option<SharedString>>,
    /// Open (controlled): the app owns it and sets it in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// `NavigationMenuContent`'s `className`.
    pub content_class: Prop<Option<SharedString>>,
    /// `NavigationMenuContent`'s content (with a `label`), else the item.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`NavigationMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationMenuItemEvent {
    /// Its content opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// shadcn's NavigationMenuItem with its NavigationMenuTrigger and
/// NavigationMenuContent.
#[component]
pub fn NavigationMenuItem(
    props: NavigationMenuItemProps,
    cx: Scope<NavigationMenuItemEvent>,
) -> impl IntoElement {
    let label = props.label;
    let content_class = props.content_class;
    let children = props.children;
    let menu = MenuContext::of();
    let id = menu.id();
    let active = computed(move || menu.active.get() == Some(id));
    let open = move || props.open.get().unwrap_or_else(|| active.get());
    // The menu opened or closed it.
    let reported = stored(false);
    effect(move || {
        let now = active.get();
        if reported.replace(now) != now {
            cx.emit(NavigationMenuItemEvent::OpenChange(now));
        }
    });
    view()
        .app_class(Some(SharedString::from(ITEM)))
        .on_layout(move |at: &Bounds<Points>| menu.place(id, *at))
        .child(dynamic(move || {
            let Some(label) = label.get() else {
                return children.into_element();
            };
            popover()
                .open(move || Some(open()))
                .anchor(move || {
                    if menu.viewport.get() {
                        menu.root.into()
                    } else {
                        None
                    }
                })
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(6.0))
                .popup_class(move || {
                    Some(menu_common::content_classes(
                        CONTENT,
                        &cn([menu_common::motion(None), DURATION]),
                        content_class.get(),
                    ))
                })
                .popup_starting_class(move || {
                    Some(SharedString::from(
                        match (menu.viewport.get(), menu.switching.get()) {
                            (false, _) => menu_common::PRESENCE,
                            (true, false) => VIEWPORT_STARTING,
                            (true, true) => VIEWPORT_NEXT,
                        },
                    ))
                })
                .popup_ending_class(move || {
                    Some(SharedString::from(
                        if menu.viewport.get() && menu.switching.get() {
                            VIEWPORT_NEXT
                        } else {
                            menu_common::PRESENCE
                        },
                    ))
                })
                .on_open_change(move |e: &PopoverEvent| {
                    if let PopoverEvent::OpenChange(now, _) = e {
                        let now = *now;
                        if active.get_untracked() != now {
                            menu.set(now.then_some(id));
                        } else {
                            // The app holds it otherwise (`open`).
                            cx.emit(NavigationMenuItemEvent::OpenChange(now));
                        }
                    }
                })
                .trigger(
                    view()
                        .on_mouse_enter(move |_: &MouseEvent| menu.enter_trigger(id))
                        .on_mouse_leave(move |_: &MouseEvent| menu.leave())
                        .app_class(move || Some(trigger_classes(open())))
                        .child(text(label))
                        .child(
                            icon(IconName::ChevronDown)
                                .app_class(move || Some(chevron_classes(open()))),
                        ),
                )
                .child(dynamic(move || {
                    view()
                        .app_class(Some(SharedString::from(HOVER)))
                        .on_mouse_enter(move |_: &MouseEvent| menu.enter_content())
                        .on_mouse_leave(move |_: &MouseEvent| menu.leave())
                        .child(children)
                        .into_element()
                }))
                .into_element()
        }))
}

/// The props of [`NavigationMenuIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuIndicatorProps {}

/// shadcn's NavigationMenuIndicator: an arrow under the open item's
/// trigger, last in the [`NavigationMenuList`].
#[component]
pub fn NavigationMenuIndicator(
    _props: NavigationMenuIndicatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let menu = MenuContext::of();
    let frame = move || {
        let id = menu.active.get()?;
        menu.frames.with(|frames| frames.get(id as usize).copied())
    };
    // It stays where it was as it fades.
    let last = stored((Points(0.0), Points(0.0)));
    let place = computed(move || {
        if let Some(now) = frame() {
            last.replace(now);
        }
        last.with(|at| *at)
    });
    view()
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::None)
        .app_class(move || Some(indicator_classes(menu.active.get().is_some())))
        .left(move || place.get().0)
        .w(move || place.get().1)
        .child(view().app_class(Some(SharedString::from(INDICATOR_ARROW))))
}

/// The indicator's classes (`data-[state=visible|hidden]`).
fn indicator_classes(visible: bool) -> SharedString {
    cn([INDICATOR, if visible { "" } else { "opacity-0" }])
}

/// A trigger's classes, open or not.
fn trigger_classes(open: bool) -> SharedString {
    cn([
        NAVIGATION_MENU_TRIGGER_STYLE,
        "group",
        if open { TRIGGER_OPEN } else { "" },
    ])
}

/// The trigger's chevron's classes, open or not.
fn chevron_classes(open: bool) -> SharedString {
    cn([CHEVRON, if open { CHEVRON_OPEN } else { "" }])
}

/// The props of [`NavigationMenuLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuLinkProps {
    /// The page it is to: its look as the current one.
    #[prop(default)]
    pub active: Prop<bool>,
    /// What screen readers call it, when its content is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its content: a title, a description.
    pub children: Prop<Children>,
}

/// The events of a [`NavigationMenuLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationMenuLinkEvent {
    /// It was pressed: go where it leads.
    Select,
}

/// shadcn's NavigationMenuLink.
#[component]
pub fn NavigationMenuLink(
    props: NavigationMenuLinkProps,
    cx: Scope<NavigationMenuLinkEvent>,
) -> impl IntoElement {
    let menu = use_context::<MenuContext>();
    view()
        .role(AccessibilityRole::Link)
        .optional_label(props.accessibility_label)
        .app_class(move || {
            Some(cn([
                LINK,
                if props.active.get() { LINK_ACTIVE } else { "" },
            ]))
        })
        .on_press(move || {
            cx.emit(NavigationMenuLinkEvent::Select);
            // As in Radix, a link chosen closes the menu.
            if let Some(menu) = menu {
                menu.set(None);
            }
        })
        .child(props.children)
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<NavigationMenu>();
    registry.register::<NavigationMenuList>();
    registry.register::<NavigationMenuItem>();
    registry.register::<NavigationMenuLink>();
    registry.register::<NavigationMenuIndicator>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = [
            ROOT,
            LIST,
            ITEM,
            CONTENT,
            DURATION,
            HOVER,
            VIEWPORT_STARTING,
            VIEWPORT_NEXT,
            INDICATOR_ARROW,
        ]
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>();
        for on in [false, true] {
            all.push(trigger_classes(on).to_string());
            all.push(indicator_classes(on).to_string());
            all.push(chevron_classes(on).to_string());
            all.push(cn([LINK, if on { LINK_ACTIVE } else { "" }]).to_string());
        }
        menu_common::assert_known(all);
    }

    /// Two contents, a link and the indicator, in the shared viewport.
    #[component]
    fn Menu() -> impl IntoElement {
        use crate as ui;
        let item = |label: &'static str, content: &'static str| {
            ui::navigation_menu_item(label).child(ui::navigation_menu_link().child(text(content)))
        };
        view()
            .p_4()
            .gap_4()
            .child(
                ui::navigation_menu().child(
                    ui::navigation_menu_list()
                        .child(item("First", "First content"))
                        .child(item("Second", "Second content"))
                        .child(ui::navigation_menu_indicator()),
                ),
            )
            .child(text("Elsewhere"))
    }

    #[test]
    fn the_pointer_opens_moves_and_closes_the_viewport() {
        use nsh_testing::{Headless, windowed_root};
        let gone = Duration::from_secs(2);
        let mut config = nsh_engine::EngineConfig::new(windowed_root::<Menu>());
        // A mouse to hover with.
        config.environment.os = nsh_core::platform::Os::MacOs;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("First").unwrap();
        // Not before the pointer rested on the trigger.
        app.hover("First").unwrap();
        app.wait(Duration::from_millis(100)).unwrap();
        assert!(app.wait_for_gone("First content", Duration::ZERO).is_ok());
        app.wait_for("First content").unwrap();
        app.hover("Second").unwrap();
        app.wait_for("Second content").unwrap();
        app.wait_for_gone("First content", gone).unwrap();
        app.hover("Elsewhere").unwrap();
        app.wait_for_gone("Second content", gone).unwrap();
        // A press opens it, and a link chosen closes it.
        app.press("First").unwrap();
        app.wait_for("First content").unwrap();
        app.press("First content").unwrap();
        app.wait_for_gone("First content", gone).unwrap();
    }
}

