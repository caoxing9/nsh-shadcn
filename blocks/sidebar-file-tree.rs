use Entry::{File, Folder};
use nsh_core::prelude::*;
use nsh_shadcn as ui;
use ui::IconName as I;

const CHANGES: [(&str, &str); 3] = [
    ("README.md", "M"),
    ("api/hello/route.ts", "U"),
    ("app/layout.tsx", "M"),
];

enum Entry {
    File(&'static str),
    Folder(&'static str, &'static [Entry]),
}

const TREE: [Entry; 10] = [
    Folder(
        "app",
        &[Folder(
                "api",
                &[
                    Folder("hello", &[File("route.ts")]),
                    File("page.tsx"),
                    File("layout.tsx"),
                    Folder("blog", &[File("page.tsx")]),
                ],
        )],
    ),
    Folder(
        "components",
        &[
            Folder("ui", &[File("button.tsx"), File("card.tsx")]),
            File("header.tsx"),
            File("footer.tsx"),
        ],
    ),
    Folder("lib", &[File("util.ts")]),
    Folder("public", &[File("favicon.ico"), File("vercel.svg")]),
    File(".eslintrc.json"),
    File(".gitignore"),
    File("next.config.js"),
    File("tailwind.config.js"),
    File("package.json"),
    File("README.md"),
];

const OPEN_FILE: &str = "button.tsx";

const OPEN_FOLDERS: [&str; 2] = ["components", "ui"];

pub fn page() -> View {
    view().flex_1().child(
        ui::sidebar_provider().child(app_sidebar()).child(
            ui::sidebar_inset()
                .child(header_with_trigger(breadcrumb(&["components", "ui"], OPEN_FILE)))
                .child(placeholder_content()),
        ),
    )
}

fn app_sidebar() -> ui::SidebarElement {
    ui::sidebar()
        .child(ui::sidebar_content().child(changes()).child(files()))
        .child(ui::sidebar_rail())
}

fn changes() -> ui::SidebarGroupElement {
    ui::sidebar_group().child(ui::sidebar_group_label("Changes")).child(
        ui::sidebar_group_content().child(ui::sidebar_menu().children(CHANGES.map(|(file, state)| {
            ui::sidebar_menu_item()
                .child(ui::sidebar_menu_button(file).icon(Some(I::File)))
                .child(ui::sidebar_menu_badge(state))
        }))),
    )
}

fn files() -> ui::SidebarGroupElement {
    ui::sidebar_group().child(ui::sidebar_group_label("Files")).child(
        ui::sidebar_group_content().child(ui::sidebar_menu().children(TREE.iter().map(tree_entry))),
    )
}

fn tree_entry(entry: &Entry) -> AnyElement {
    match entry {
        File(name) => ui::sidebar_menu_button(*name)
            .icon(Some(I::File))
            .is_active(*name == OPEN_FILE)
            .app_class(cls(if *name == OPEN_FILE { "bg-transparent" } else { "" }))
            .into_element(),
        Folder(name, entries) => folder(name, entries).into_element(),
    }
}

fn folder(name: &'static str, entries: &'static [Entry]) -> ui::SidebarMenuItemElement {
    let open = signal(OPEN_FOLDERS.contains(&name));
    ui::sidebar_menu_item().child(
        ui::collapsible()
            .open(move || Some(open.get()))
            .on_open_change(move |now: &bool| open.set(*now))
            .child(
                ui::collapsible_trigger().child(
                    ui::sidebar_menu_button("")
                        .label(None)
                        .in_trigger(true)
                        .child(ui::icon(I::ChevronRight).app_class(move || {
                            cls(if open.get() {
                                "size-4 shrink-0 transition-transform rotate-90"
                            } else {
                                "size-4 shrink-0 transition-transform"
                            })
                        }))
                        .child(ui::icon(I::Folder).app_class(cls("size-4 shrink-0")))
                        .child(span(name, "truncate")),
                ),
            )
            .child(
                ui::collapsible_content()
                    .child(ui::sidebar_menu_sub().children(entries.iter().map(tree_entry))),
            ),
    )
}

fn breadcrumb(ancestors: &[&'static str], page: &'static str) -> ui::BreadcrumbElement {
    let mut list = ui::breadcrumb_list();
    for ancestor in ancestors {
        list = list
            .child(
                ui::breadcrumb_item()
                    .app_class(cls("hidden md:flex"))
                    .child(ui::breadcrumb_link(*ancestor).href("#")),
            )
            .child(ui::breadcrumb_separator().app_class(cls("hidden md:flex")));
    }
    ui::breadcrumb().child(list.child(ui::breadcrumb_item().child(ui::breadcrumb_page(page))))
}

fn header() -> View {
    div("flex h-16 shrink-0 items-center gap-2 border-b border-border px-4")
}

fn header_with_trigger(breadcrumb: ui::BreadcrumbElement) -> View {
    header()
        .child(ui::sidebar_trigger().app_class(cls("-ml-1")))
        .child(ui::separator().vertical().app_class(cls("mr-2 h-4")))
        .child(breadcrumb)
}

fn placeholder_content() -> View {
    let tile = || div("aspect-video rounded-xl bg-muted/50");
    div("flex flex-1 flex-col gap-4 p-4")
        .child(div("grid auto-rows-min gap-4 md:grid-cols-3").child(tile()).child(tile()).child(tile()))
        .child(div("flex-1 rounded-xl bg-muted/50"))
}

fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}

fn span(content: impl IntoReactive<SharedString>, class: &'static str) -> Text {
    text(content).app_class(cls(class))
}
