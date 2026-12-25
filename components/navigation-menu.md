# Navigation Menu

> A collection of links for navigating websites. shadcn/ui's Navigation Menu for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/navigation-menu/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/navigation_menu.rs · shadcn/ui: https://ui.shadcn.com/docs/components/navigation-menu · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// `navigation-menu-demo.tsx` (its desktop look: `viewport={false}`).
fn navigation_menu() -> View {
    use ui::IconName;
    let last = signal(SharedString::from("none"));
    let link = move |title: &'static str| {
        ui::navigation_menu_link().on_select(move || last.set(title.into()))
    };
    // `ListItem`: a title and two lines of description.
    let list_item = move |title: &'static str, description: &'static str| {
        view().child(
            link(title)
                .child(line(title, "text-sm leading-none font-medium"))
                .child(line(description, "line-clamp-2 text-sm leading-snug text-muted-foreground")),
        )
    };
    let components = [
        ("Alert Dialog", "A modal dialog that interrupts the user with important content and expects a response."),
        ("Hover Card", "For sighted users to preview content available behind a link."),
        ("Progress", "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar."),
        ("Scroll-area", "Visually or semantically separates content."),
        ("Tabs", "A set of layered sections of content—known as tab panels—that are displayed one at a time."),
        ("Tooltip", "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it."),
    ];
    let mut components_grid = class("grid gap-2 sm:w-[400px] md:w-[500px] md:grid-cols-2 lg:w-[600px]");
    for (title, description) in components {
        components_grid = components_grid.child(list_item(title, description));
    }
    let titled = move |title: &'static str, description: &'static str| {
        link(title)
            .child(line(title, "font-medium"))
            .child(line(description, "text-muted-foreground"))
    };
    let with_icon = move |icon: IconName, title: &'static str| {
        link(title)
            .app_class(Some(SharedString::from("flex-row items-center gap-2")))
            .child(ui::icon(icon).app_class(Some(SharedString::from("size-4 text-muted-foreground"))))
            .child(text(title))
    };
    view()
        .gap_4()
        .items_start()
        .child(
            ui::navigation_menu().viewport(false).child(
                ui::navigation_menu_list()
                    .app_class(Some(SharedString::from("flex-wrap")))
                    .child(
                        ui::navigation_menu_item("Home").child(
                            class("grid gap-2 md:w-[400px] lg:w-[500px] lg:grid-cols-[.75fr_1fr]")
                                .child(
                                    class("row-span-3").child(
                                        link("shadcn/ui")
                                            .app_class(Some(SharedString::from(
                                                "flex h-full w-full flex-col justify-end rounded-md \
                                                 bg-linear-to-b from-muted/50 to-muted p-4 outline-hidden \
                                                 transition-all duration-200 select-none focus:shadow-md md:p-6",
                                            )))
                                            .child(line("shadcn/ui", "mb-2 text-lg font-medium sm:mt-4"))
                                            .child(line(
                                                "Beautifully designed components built with Tailwind CSS.",
                                                "text-sm leading-tight text-muted-foreground",
                                            )),
                                    ),
                                )
                                .child(list_item(
                                    "Introduction",
                                    "Re-usable components built using Radix UI and Tailwind CSS.",
                                ))
                                .child(list_item(
                                    "Installation",
                                    "How to install dependencies and structure your app.",
                                ))
                                .child(list_item(
                                    "Typography",
                                    "Styles for headings, paragraphs, lists...etc",
                                )),
                        ),
                    )
                    .child(ui::navigation_menu_item("Components").child(components_grid))
                    .child(
                        ui::navigation_menu_link_item().child(
                            link("Docs")
                                .app_class(Some(SharedString::from(ui::NAVIGATION_MENU_TRIGGER_STYLE)))
                                .child(text("Docs")),
                        ),
                    )
                    .child(
                        ui::navigation_menu_item("List").child(
                            class("grid w-[300px] gap-4").child(
                                view()
                                    .child(titled("Components", "Browse all components in the library."))
                                    .child(titled("Documentation", "Learn how to use the library."))
                                    .child(titled("Blog", "Read our latest blog posts.")),
                            ),
                        ),
                    )
                    .child(
                        ui::navigation_menu_item("Simple").child(
                            class("grid w-[200px] gap-4").child(
                                view()
                                    .child(link("Components").child(text("Components")))
                                    .child(link("Documentation").child(text("Documentation")))
                                    .child(link("Blocks").child(text("Blocks"))),
                            ),
                        ),
                    )
                    .child(
                        ui::navigation_menu_item("With Icon").child(
                            class("grid w-[200px] gap-4").child(
                                view()
                                    .child(with_icon(IconName::CircleHelp, "Backlog"))
                                    .child(with_icon(IconName::Circle, "To Do"))
                                    .child(with_icon(IconName::CircleCheck, "Done")),
                            ),
                        ),
                    ),
            ),
        )
        .child(chosen(last))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A navigation menu: `navigation_menu().child(navigation_menu_list().child(items))`.
pub fn navigation_menu() -> NavigationMenuElement;
/// A navigation menu's list of items.
pub fn navigation_menu_list() -> NavigationMenuListElement;
/// A navigation menu's item whose trigger reads `label`; its children are the content.
pub fn navigation_menu_item(label: impl Into<SharedString>) -> NavigationMenuItemElement;
/// A navigation menu's item without a trigger: its children (a link).
pub fn navigation_menu_link_item() -> NavigationMenuItemElement;
/// The arrow under a navigation menu's open item, last in its list.
pub fn navigation_menu_indicator() -> NavigationMenuIndicatorElement;
/// A navigation menu's link.
pub fn navigation_menu_link() -> NavigationMenuLinkElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import {
  NavigationMenu,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  navigationMenuTriggerStyle,
} from "nsh-shadcn";

export function NavigationMenuExample() {
  const page = signal("");
  return (
    <NavigationMenu>
      <NavigationMenuList>
        <NavigationMenuItem label="Components">
          <View class="w-[300px] gap-1">
            <NavigationMenuLink onSelect={() => page.set("alert-dialog")}>
              <Text class="text-sm font-medium">Alert Dialog</Text>
              <Text class="text-sm text-muted-foreground">Interrupts the user and expects a response.</Text>
            </NavigationMenuLink>
          </View>
        </NavigationMenuItem>
        <NavigationMenuLink class={navigationMenuTriggerStyle()} onSelect={() => page.set("docs")}>
          <Text>Docs</Text>
        </NavigationMenuLink>
      </NavigationMenuList>
    </NavigationMenu>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### NavigationMenu

shadcn's NavigationMenu: links and menus of links, for a site's navigation.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `viewport` | `boolean` | `bool` | `true` | Every content shows in one place, under the menu's start (default true); `false`: each under its own trigger. |
| `children` | `JSX.Element` | `.child(..)` |  | Its list (`NavigationMenuList`). |

### NavigationMenuList

shadcn's NavigationMenuList: the row of items.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | Its items (`NavigationMenuItem`). |

### NavigationMenuItem

shadcn's NavigationMenuItem with its NavigationMenuTrigger and NavigationMenuContent.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | `NavigationMenuTrigger`'s text; without it the children are the item (a link). |
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns it and sets it in `onOpenChange`. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `NavigationMenuContent`'s `className`. |
| `children` | `JSX.Element` | `.child(..)` |  | `NavigationMenuContent`'s content (with a `label`), else the item. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | Its content opened or closed. |

### NavigationMenuIndicator

shadcn's NavigationMenuIndicator: an arrow under the open item's trigger, last in the `NavigationMenuList`.

### NavigationMenuLink

shadcn's NavigationMenuLink.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `active` | `boolean` | `bool` | `false` | The page it is to: its look as the current one. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call it, when its content is not enough. |
| `children` | `JSX.Element` | `.child(..)` |  | Its content: a title, a description. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `() => void` | `.on_select(\|\| ..)` | It was pressed: go where it leads. |

## Where it differs from shadcn/ui in the browser

- `viewport` (default true): every content shows in one place, under the menu's start, as in shadcn's `NavigationMenuViewport`; `false`: each under its own trigger (what shadcn's demo uses on the desktop). The viewport is no element of its own: each content is a popup with the viewport's look, so from one to the next they cross-fade, and the size changes at once (NSH's transitions do not animate layout) where Radix animates it and slides the contents (`data-[motion=…]`).
- `NavigationMenuIndicator` goes in the list, as in Radix, and moves to the open item at once.
- `NavigationMenuItem` draws its `NavigationMenuTrigger` from its `label` and takes its `NavigationMenuContent` as children (`content_class` is the content's `className`); an item without a `label` places its children as they are (a `NavigationMenuLink`).
- `data-[state=open]:` on the trigger, and `group-data-[state=open]:` on its chevron, follow the popover's open state, which nsh-base reports (`onOpenChange`): nsh-base gives the trigger's states to a node around the view a Rust component fills the trigger with, so the trigger's own `focus:` and `focus-visible:` classes are not drawn either.
- The content's `group-data-[viewport=false]/navigation-menu:…` classes are the popover's own; `top-full mt-1.5` is its offset of 6 below the trigger, `md:absolute md:w-auto top-0 left-0 w-full` is nsh-base's placement; `**:data-[slot=navigation-menu-link]:focus:…` (no descendant selectors) is left out. The `fade-in-0 zoom-in-95` entrance and exit are nsh-base's popup transitions (`menu_common.rs`).
- The root's `max-w-max flex-1` (grow, but no wider than the items) is left out, which leaves it as wide as its items: NSH has no `max-w-max`.
- `list-none` (a `<ul>`'s bullets) and `outline-1` are left out: NSH has no list markers, and its focus ring is the `ring` classes. `transition-[color,box-shadow]` is `transition`.
- `NavigationMenuLink`'s `data-[active=true]:` is the `active` prop's; `[&_svg]:…` is the app's icon's own class (`size-4 text-muted-foreground`).
