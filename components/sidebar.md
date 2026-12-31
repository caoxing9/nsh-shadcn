# Sidebar

> A composable, themeable and customizable sidebar component. shadcn/ui's Sidebar for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/sidebar/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/sidebar.rs · shadcn/ui: https://ui.shadcn.com/docs/components/sidebar · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn sidebar_page() -> View {
    use ui::IconName as I;
    let items = [
        ("Home", I::House),
        ("Inbox", I::Inbox),
        ("Calendar", I::Calendar),
        ("Search", I::Search),
        ("Settings", I::Settings),
    ];
    let mut menu = ui::sidebar_menu();
    for (i, (label, icon)) in items.into_iter().enumerate() {
        let mut item = ui::sidebar_menu_item().child(
            ui::sidebar_menu_button(label)
                .icon(Some(icon))
                .is_active(i == 0)
                .tooltip(Some(label.into())),
        );
        if label == "Inbox" {
            item = item.child(ui::sidebar_menu_badge("24"));
        }
        menu = menu.child(item);
    }
    let sidebar = ui::sidebar()
        .variant(ui::SidebarVariant::Inset)
        .collapsible(ui::SidebarCollapsible::Icon)
        .child(
            ui::sidebar_header().child(
                ui::sidebar_menu().child(
                    ui::sidebar_menu_item().child(
                        ui::sidebar_menu_button("Acme Inc")
                            .label(None)
                            .size(ui::SidebarMenuButtonSize::Lg)
                            .child(
                                div(
                                    "flex aspect-square size-8 items-center justify-center rounded-lg \
                                     bg-sidebar-primary text-sidebar-primary-foreground",
                                )
                                .child(ui::icon(I::GalleryVerticalEnd)),
                            )
                            .child(
                                div("flex flex-1 flex-col text-left text-sm leading-tight")
                                    .child(span("Acme Inc", "truncate font-medium"))
                                    .child(span("Enterprise", "truncate text-xs")),
                            )
                            .child(ui::icon(I::ChevronsUpDown).app_class(Some("ml-auto".into()))),
                    ),
                ),
            ),
        )
        .child(
            ui::sidebar_content().child(
                ui::sidebar_group()
                    .child(ui::sidebar_group_label("Application"))
                    .child(ui::sidebar_group_content().child(menu)),
            ),
        )
        .child(ui::sidebar_separator())
        .child(
            ui::sidebar_footer().child(
                ui::sidebar_menu().child(
                    ui::sidebar_menu_item()
                        .child(ui::sidebar_menu_button("shadcn").icon(Some(I::User))),
                ),
            ),
        );
    let inset = ui::sidebar_inset()
        .child(
            div("flex h-16 shrink-0 items-center gap-2 px-4")
                .child(ui::sidebar_trigger().app_class(Some("-ml-1 size-7".into())))
                .child(div("mr-2 h-4 w-px shrink-0 bg-border"))
                .child(span("Dashboard", "text-sm text-foreground")),
        )
        .child(
            div("flex flex-1 flex-col gap-4 p-4 pt-0")
                .child(
                    div("grid auto-rows-min gap-4 grid-cols-3")
                        .child(div("aspect-video rounded-xl bg-muted/50"))
                        .child(div("aspect-video rounded-xl bg-muted/50"))
                        .child(div("aspect-video rounded-xl bg-muted/50")),
                )
                .child(div("flex-1 rounded-xl bg-muted/50")),
        );
    view().child(
        ui::sidebar_provider()
            .app_class(Some("!min-h-0 h-[508px] rounded-lg border border-border".into()))
            .child(sidebar)
            .child(inset),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// The state of a sidebar and the row it is laid out in, open at first.
pub fn sidebar_provider() -> SidebarProviderElement;
/// A sidebar, in a `SidebarProvider`.
pub fn sidebar() -> SidebarElement;
/// The top of a `Sidebar`.
pub fn sidebar_header() -> SidebarHeaderElement;
/// The bottom of a `Sidebar`.
pub fn sidebar_footer() -> SidebarFooterElement;
/// The groups of a `Sidebar`, which scroll.
pub fn sidebar_content() -> SidebarContentElement;
/// A section of a `Sidebar`.
pub fn sidebar_group() -> SidebarGroupElement;
/// A `SidebarGroup`'s title.
pub fn sidebar_group_label(label: impl Into<SharedString>) -> SidebarGroupLabelElement;
/// A `SidebarGroup`'s menu.
pub fn sidebar_group_content() -> SidebarGroupContentElement;
/// A list of `SidebarMenuItem`s.
pub fn sidebar_menu() -> SidebarMenuElement;
/// An item of a `SidebarMenu`.
pub fn sidebar_menu_item() -> SidebarMenuItemElement;
/// An item's button: `sidebar_menu_button("Inbox").icon(Some(IconName::Inbox))`.
pub fn sidebar_menu_button(label: impl Into<SharedString>) -> SidebarMenuButtonElement;
/// A line between a `Sidebar`'s parts.
pub fn sidebar_separator() -> SidebarSeparatorElement;
/// The button that opens and collapses the sidebar.
pub fn sidebar_trigger() -> SidebarTriggerElement;
/// A small button at the end of an item's button: `sidebar_menu_action().show_on_hover(true)`.
pub fn sidebar_menu_action() -> SidebarMenuActionElement;
/// A count at the end of an item's button: `sidebar_menu_badge("24")`.
pub fn sidebar_menu_badge(label: impl Into<SharedString>) -> SidebarMenuBadgeElement;
/// An item of a `SidebarMenu` that loads.
pub fn sidebar_menu_skeleton() -> SidebarMenuSkeletonElement;
/// A small button beside a `SidebarGroup`'s title.
pub fn sidebar_group_action() -> SidebarGroupActionElement;
/// A field in a `SidebarHeader`: `sidebar_input().placeholder(Some("Search".into()))`.
pub fn sidebar_input() -> SidebarInputElement;
/// The items under a `SidebarMenuItem`.
pub fn sidebar_menu_sub() -> SidebarMenuSubElement;
/// An item of a `SidebarMenuSub`.
pub fn sidebar_menu_sub_item() -> SidebarMenuSubItemElement;
/// A `SidebarMenuSubItem`'s link: `sidebar_menu_sub_button("History")`.
pub fn sidebar_menu_sub_button(label: impl Into<SharedString>) -> SidebarMenuSubButtonElement;
/// The strip along a `Sidebar`'s inner edge that opens and collapses it.
pub fn sidebar_rail() -> SidebarRailElement;
/// The content beside a `Sidebar`.
pub fn sidebar_inset() -> SidebarInsetElement;
```

Also in Rust:

```rust
/// The sidebar of the `SidebarProvider` around the component calling it (shadcn's `useSidebar()`); `None` outside one. Call it in a component's body, as a hook.
pub fn use_sidebar() -> Option<UseSidebar>;
impl UseSidebar {
    /// `expanded` or `collapsed`.
    pub fn state(&self) -> SidebarState;
    /// Open (expanded).
    pub fn open(&self) -> bool;
    /// Opens or collapses it.
    pub fn set_open(&self, open: bool);
    /// The window is narrower than 768 points: the sidebar is a sheet.
    pub fn is_mobile(&self) -> bool;
    /// The sheet of a narrow window is open.
    pub fn open_mobile(&self) -> bool;
    /// Opens or closes the sheet of a narrow window.
    pub fn set_open_mobile(&self, open: bool);
    /// Opens it while collapsed, collapses it while open (in a narrow window, its sheet).
    pub fn toggle_sidebar(&self);
    /// How it collapsed, while collapsed (`None` while open or when it does not collapse): the sidebar's `data-collapsible`, which shadcn's `group-data-[collapsible=icon]:` reads.
    pub fn collapsible(&self) -> Option<SidebarCollapsible>;
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from "nsh-shadcn";

const pages = [
  { title: "Home", icon: "house" },
  { title: "Inbox", icon: "inbox" },
  { title: "Settings", icon: "settings" },
] as const;

export function SidebarExample() {
  const page = signal("Home");
  return (
    <SidebarProvider>
      <Sidebar collapsible="icon">
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel label="Application" />
            <SidebarGroupContent>
              <SidebarMenu>
                <Each of={pages}>
                  {(item) => (
                    <SidebarMenuItem>
                      <SidebarMenuButton
                        label={item().title}
                        icon={item().icon}
                        tooltip={item().title}
                        isActive={page() === item().title}
                        onPress={() => page.set(item().title)}
                      />
                    </SidebarMenuItem>
                  )}
                </Each>
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <SidebarInset>
        <View class="h-16 flex-row items-center gap-2 px-4">
          <SidebarTrigger />
          <Text class="text-sm">{page()}</Text>
        </View>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### SidebarProvider

shadcn's SidebarProvider: the sidebar's state, and the row of the sidebar and the content beside it. `mod+b` toggles it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (expanded), held by the app; without it the provider keeps its own, from `defaultOpen`. |
| `defaultOpen` | `boolean` | `bool` | `true` | Open at first (default true). |
| `sidebarWidth` | `number` | `Points` | `WIDTH` | How wide the open sidebar is, in points (shadcn's `--sidebar-width`; default 256). The mobile sheet keeps its 288. |
| `children` | `JSX.Element` | `.child(..)` |  | The `Sidebar` and the `SidebarInset`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | The sidebar opened or collapsed. |

### Sidebar

shadcn's Sidebar: the panel at the edge of its `SidebarProvider`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `side` | `"left" \| "right"` | `SidebarSide` | `"left"` | `left` (the default) or `right`. |
| `variant` | `"sidebar" \| "floating" \| "inset"` | `SidebarVariant` | `"sidebar"` | `sidebar` (the default), `floating` or `inset`. |
| `collapsible` | `"offcanvas" \| "icon" \| "none"` | `SidebarCollapsible` | `"offcanvas"` | `offcanvas` (the default), `icon` or `none`. |
| `children` | `JSX.Element` | `.child(..)` |  | Its header, content and footer (made again when the window gets narrower or wider than 768 points). |

### SidebarHeader

shadcn's SidebarHeader: the top of the sidebar.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarFooter

shadcn's SidebarFooter: the bottom of the sidebar.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarContent

shadcn's SidebarContent: the groups between the header and the footer, which scroll (`overflow-auto`).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarGroup

shadcn's SidebarGroup: a section of the sidebar.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarGroupLabel

shadcn's SidebarGroupLabel: a group's title, hidden while collapsed to icons.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string` | `SharedString` |  | Its text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text (the chevron of a group that collapses). |

### SidebarGroupContent

shadcn's SidebarGroupContent: a group's menu.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarMenu

shadcn's SidebarMenu: a list of items.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarMenuItem

shadcn's SidebarMenuItem: an item of a `SidebarMenu`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarMenuButton

shadcn's SidebarMenuButton: an item's button, its icon and label.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the text (all that shows while collapsed to icons). |
| `isActive` | `boolean` | `bool` | `false` | The page it leads to is the one shown (`isActive`). |
| `variant` | `"default" \| "outline"` | `SidebarMenuButtonVariant` | `"default"` | `default` or `outline`. |
| `size` | `"default" \| "sm" \| "lg"` | `SidebarMenuButtonSize` | `"default"` | `default`, `sm` or `lg`. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `inTrigger` | `boolean` | `bool` | `false` | Laid in another component's trigger (shadcn's `<CollapsibleTrigger asChild>` or `<DropdownMenuTrigger asChild>` around it): it takes no presses and is no button for screen readers, so the trigger around it gets them. Read once, when it is made. |
| `tooltip` | `string \| null` | `Option<SharedString>` |  | What it says beside itself, under the pointer, while the sidebar is collapsed to icons. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### SidebarSeparator

shadcn's SidebarSeparator: a line between the sidebar's parts.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarTrigger

shadcn's SidebarTrigger: a ghost icon button that opens and collapses the sidebar.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (shadcn's `sr-only` text). |

### SidebarMenuAction

shadcn's SidebarMenuAction: a small button at the end of an item's button, hidden while the sidebar is collapsed to icons.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `showOnHover` | `boolean` | `bool` | `false` | Hidden until the pointer is over its item or the item has the keyboard focus (`showOnHover`). |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (shadcn's `sr-only` text). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the icon: a menu whose trigger is the icon. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### SidebarMenuBadge

shadcn's SidebarMenuBadge: a count at the end of an item's button, hidden while the sidebar is collapsed to icons.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text, a count. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text. |

### SidebarMenuSkeleton

shadcn's SidebarMenuSkeleton: an item that loads.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `showIcon` | `boolean` | `bool` | `false` | A block where the icon goes (`showIcon`). |
| `width` | `number` | `f32` | `70` | How much of the row its text takes at most, in percent (default 70; random from 50 to 90 in shadcn). |

### SidebarGroupAction

shadcn's SidebarGroupAction: a small button beside a group's title, hidden while the sidebar is collapsed to icons.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (shadcn's `sr-only` text). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the icon. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### SidebarInput

shadcn's SidebarInput: a field in the sidebar's header, to search.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string \| null` | `Option<SharedString>` |  | The text (controlled): the app keeps it and sets the one `onChange` reports. Without it the field keeps its own. |
| `placeholder` | `string \| null` | `Option<SharedString>` |  | Shown while the field is empty. |
| `disabled` | `boolean` | `bool` | `false` | No focus, no editing, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onChange` | `(e: { value: string }) => void` | `.on_change(\|value: &SharedString\| ..)` | The user changed the text: the text now. |
| `onSubmit` | `(e: { value: string }) => void` | `.on_submit(\|value: &SharedString\| ..)` | Return was pressed: its text. |

### SidebarMenuSub

shadcn's SidebarMenuSub: the items under an item, hidden while the sidebar is collapsed to icons.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarMenuSubItem

shadcn's SidebarMenuSubItem: an item of a `SidebarMenuSub`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarMenuSubButton

shadcn's SidebarMenuSubButton: a link of a `SidebarMenuSubItem`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | Its text. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the text. |
| `size` | `"sm" \| "md"` | `SidebarMenuSubButtonSize` | `"md"` | `sm` or `md` (the default). |
| `isActive` | `boolean` | `bool` | `false` | The page it leads to is the one shown (`isActive`). |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### SidebarRail

shadcn's SidebarRail: a thin strip along the sidebar's inner edge that opens and collapses it, its line shown under the pointer.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

### SidebarInset

shadcn's SidebarInset: the content beside an `inset` sidebar (the page beside any other).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

## Where it differs from shadcn/ui in the browser

- `group-data-[collapsible=…]`, `group-data-[variant=…]`, `group-data-[side=…]` and `peer-data-[…]` read the sidebar's state, which its parts know through context: each picks the classes of the state it is in.
- The CSS variables are written out (NSH has no `calc()`): `w-(--sidebar-width)` is `w-[256px]` (16rem), or the provider's `sidebar_width` (shadcn's `style={{ "--sidebar-width": "18rem" }}`), `--sidebar-width-icon` 48 points, `calc(var(--sidebar-width-icon)+(--spacing(4)))` 64 and its `+2px` 66, `left-[calc(var(--sidebar-width)*-1)]` `left-[-256px]`.
- The sidebar's container is `fixed inset-y-0 h-svh` in shadcn: placed in the window. Here it is `absolute inset-y-0` in the sidebar, so the sidebar sits where its provider is laid out, and the provider clips (`overflow-hidden`) the sidebar that slides off the canvas.
- `md:block` / `md:flex` (the desktop layout) and `isMobile` follow the window's width (`window()`), wherever the sidebar is in it. The mobile sheet is `nsh_base::Sheet` with the classes shadcn's `Sheet` and `SheetContent` have; its `sr-only` title is the sheet's label. Its parts look as in an open sidebar: shadcn's `group-data-*` find no sidebar around them there.
- `transition-[width]`, `transition-[left,right,width]`, `transition-[margin,opacity]` and `transition-[width,height,padding]`: NSH's transitions do not animate layout, so the widths, margins and paddings change at once; the label's `opacity` fades (`transition`).
- `size-8!`, `p-2!`, `p-0!` of a collapsed sidebar's buttons are these classes' `!` forms.
- `border` (the global border color) is `border-border`.
- `[&>svg]:size-4` and `[&>span:last-child]:truncate` are the button's `icon` (`size-4 shrink-0`) and its label's `truncate` (with `min-w-0 shrink`: NSH's flex items do not shrink by default).
- `SidebarMenuButton`'s `tooltip` is its text; it is `nsh_base::Tooltip` with the classes of shadcn's `TooltipContent` (`side="right"`), shown only while collapsed.
- `SidebarMenuBadge`'s `peer-data-[size=…]` and `peer-data-[active=true]` follow the item's button, as `SidebarMenuAction`'s; `peer-hover/menu-button:…` is left out.
- `SidebarMenuSkeleton`'s random width (50 to 90%) is its `width` prop, 70% by default. It and [`SidebarInput`] are drawn with Skeleton's classes and with Input.
- `peer`, `peer/menu-button` are left out: NSH has no `peer-*` variants (the parts read the state instead). A [`SidebarMenuItem`] tells its button and action about each other: the button's `group-has-data-[sidebar=menu-action]/menu-item:pr-8` applies while an action is in its item, and the action's `peer-data-[size=…]/menu-button:top-*` and `peer-data-[active=true]/menu-button:text-sidebar-accent-foreground` follow the button's `size` and `isActive`. `peer-hover/menu-button:text-sidebar-accent-foreground` is left out.
- `SidebarMenuAction`: `md:opacity-0` (`showOnHover`) is `opacity-0`, written before the `group-focus-within/menu-item:` and `group-hover/menu-item:opacity-100` it gives way to (in CSS those win by specificity); `data-[state=open]:opacity-100` (its menu open) is the app's class; `after:absolute after:-inset-2 md:after:hidden` (a hit area on phones) is left out. Its content is its children: an `icon`, or a menu whose trigger is the icon (shadcn's `<DropdownMenuTrigger asChild><SidebarMenuAction>`): the menu's trigger takes the presses inside it.
- `SidebarMenuButton`'s `in_trigger` is shadcn's `<CollapsibleTrigger asChild>` / `<DropdownMenuTrigger asChild>` around it: NSH gives a press to the innermost view that takes presses, so a button inside a trigger takes none (and is no button for screen readers): the trigger around it does. Its `data-[state=open]:` looks are the app's classes, from the menu's open state.
- `SidebarMenuSubButton` is an `<a>`: a view with the link role and a `press` event; `aria-disabled:` is `disabled:`. `[&>svg]:…` is its `icon`, `[&>span:last-child]:truncate` its label's.
- `SidebarRail`: `hidden … sm:flex` is `flex`; its `after:` line is a view inside it, shown on hover through `group-hover/rail:` (the rail is `group/rail`); `in-data-[side=…]:cursor-*` and the `[[data-side=…][data-state=collapsed]_&]:cursor-*` / `[[data-side=…][data-collapsible=offcanvas]_&]:…` selectors read the sidebar's state. The rail straddles the sidebar's edge; NSH (as AppKit) takes presses only inside the sidebar, so the half over the content does not take them.
- `min-h-svh` is the provider's, as shadcn's; an app that places it in a box gives it the box's height (`.app_class("!min-h-0 h-full")`: a later `min-h-0` alone does not win over `min-h-svh` in NSH).
