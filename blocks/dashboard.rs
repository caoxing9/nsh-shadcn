use nsh_core::prelude::*;
use nsh_shadcn as ui;

pub fn page() -> View {
    view()
        .flex_1()
        .child(
            ui::sidebar_provider()
                .sidebar_width(Points(288.0))
                .app_class(cls("h-svh"))
                .child(app_sidebar::app_sidebar())
                .child(
                    scroll()
                        .app_class(cls("h-full min-w-0 flex-1"))
                        .test_id("page")
                        .child(div("flex flex-row").child(inset().app_class(cls("min-w-0 shrink")))),
                ),
        )
        .child(ui::toaster())
}

fn inset() -> ui::SidebarInsetElement {
    ui::sidebar_inset().child(site_header::site_header()).child(
        div("flex flex-1 flex-col").child(
            div("@container/main flex flex-1 flex-col gap-2").child(
                div("flex flex-col gap-4 py-4 md:gap-6 md:py-6")
                    .child(section_cards::section_cards())
                    .child(div("px-4 lg:px-6").child(visitors_chart::visitors_chart()))
                    .child(sections_table::sections_table()),
            ),
        ),
    )
}

mod app_sidebar {
    use nsh_core::prelude::*;
    use nsh_icon::Icon;
    use nsh_icon_tabler::Tabler;
    use nsh_shadcn as ui;

    use super::{cls, div, span};

    const NAV_MAIN: [(&str, Icon); 5] = [
        ("Dashboard", Tabler::Dashboard),
        ("Lifecycle", Tabler::ListDetails),
        ("Analytics", Tabler::ChartBar),
        ("Projects", Tabler::Folder),
        ("Team", Tabler::Users),
    ];

    const DOCUMENTS: [(&str, Icon); 3] = [
        ("Data Library", Tabler::Database),
        ("Reports", Tabler::Report),
        ("Word Assistant", Tabler::FileWord),
    ];

    const NAV_SECONDARY: [(&str, Icon); 3] = [
        ("Settings", Tabler::Settings),
        ("Get Help", Tabler::Help),
        ("Search", Tabler::Search),
    ];

    const USER_NAME: &str = "shadcn";
    const USER_EMAIL: &str = "m@example.com";

    pub fn app_sidebar() -> ui::SidebarElement {
        ui::sidebar()
            .variant(ui::SidebarVariant::Inset)
            .collapsible(ui::SidebarCollapsible::Offcanvas)
            .child(ui::sidebar_header().child(brand()))
            .child(
                ui::sidebar_content()
                    .child(nav_main())
                    .child(nav_documents())
                    .child(nav_secondary()),
            )
            .child(ui::sidebar_footer().child(nav_user()))
    }

    fn brand() -> ui::SidebarMenuElement {
        ui::sidebar_menu().child(
            ui::sidebar_menu_item().child(
                ui::sidebar_menu_button("")
                    .label(None)
                    .app_class(cls("p-1.5"))
                    .child(ui::icon(Tabler::InnerShadowTop).app_class(cls("size-5")))
                    .child(span("Acme Inc.", "text-base font-semibold")),
            ),
        )
    }

    fn nav_buttons(items: &[(&'static str, Icon)]) -> impl Iterator<Item = ui::SidebarMenuItemElement> {
        items
            .iter()
            .map(|&(title, icon)| ui::sidebar_menu_item().child(ui::sidebar_menu_button(title).icon(Some(icon))))
    }

    fn nav_main() -> ui::SidebarGroupElement {
        ui::sidebar_group().child(
            ui::sidebar_group_content()
                .app_class(cls("flex flex-col gap-2"))
                .child(
                    ui::sidebar_menu().child(
                        ui::sidebar_menu_item()
                            .app_class(cls("flex flex-row items-center gap-2"))
                            .child(
                                ui::sidebar_menu_button("Quick Create")
                                    .icon(Some(Tabler::CirclePlusFilled))
                                    .tooltip(Some("Quick Create".into()))
                                    .app_class(cls(
                                        "min-w-8 shrink bg-primary text-primary-foreground duration-200 ease-linear \
                                         hover:bg-primary/90 hover:text-primary-foreground active:bg-primary/90 \
                                         active:text-primary-foreground",
                                    )),
                            )
                            .child(
                                ui::button("")
                                    .label(None)
                                    .accessibility_label(Some("Inbox".into()))
                                    .outline()
                                    .size_icon()
                                    .icon(Some(Tabler::Mail))
                                    .app_class(cls("size-8")),
                            ),
                    ),
                )
                .child(ui::sidebar_menu().children(nav_buttons(&NAV_MAIN))),
        )
    }

    fn nav_documents() -> ui::SidebarGroupElement {
        ui::sidebar_group().child(ui::sidebar_group_label("Documents")).child(
            ui::sidebar_menu()
                .children(DOCUMENTS.map(|(name, icon)| {
                    ui::sidebar_menu_item()
                        .child(ui::sidebar_menu_button(name).icon(Some(icon)))
                        .child(document_actions())
                }))
                .child(
                    ui::sidebar_menu_item().child(
                        ui::sidebar_menu_button("More")
                            .icon(Some(Tabler::Dots))
                            .app_class(cls("text-sidebar-foreground/70")),
                    ),
                ),
        )
    }

    fn document_actions() -> ui::SidebarMenuActionElement {
        let open = signal(false);
        ui::sidebar_menu_action()
            .show_on_hover(true)
            .accessibility_label(Some("More".into()))
            .app_class(move || {
                cls(if open.get() {
                    "rounded-sm bg-accent opacity-100"
                } else {
                    "rounded-sm"
                })
            })
            .child(
                ui::dropdown_menu()
                    .side(Placement::Right)
                    .align(Align::Start)
                    .content_class(cls("w-24 rounded-lg"))
                    .on_open_change(move |now: &bool| open.set(*now))
                    .trigger(ui::icon(Tabler::Dots).app_class(cls("size-4 shrink-0")))
                    .child(ui::dropdown_menu_item("Open").icon(Some(Tabler::Folder)))
                    .child(ui::dropdown_menu_item("Share").icon(Some(Tabler::Share3)))
                    .child(ui::dropdown_menu_separator())
                    .child(ui::dropdown_menu_item("Delete").destructive().icon(Some(Tabler::Trash))),
            )
    }

    fn nav_secondary() -> ui::SidebarGroupElement {
        ui::sidebar_group()
            .app_class(cls("mt-auto"))
            .child(ui::sidebar_group_content().child(ui::sidebar_menu().children(nav_buttons(&NAV_SECONDARY))))
    }

    fn avatar(class: &'static str) -> ui::AvatarElement {
        ui::avatar("CN")
            .alt(Some(USER_NAME.into()))
            .app_class(cls(class))
            .fallback_class(cls("rounded-lg"))
    }

    fn name_and_email() -> View {
        div("grid flex-1 text-left text-sm leading-tight")
            .child(span(USER_NAME, "truncate font-medium"))
            .child(span(USER_EMAIL, "truncate text-xs text-muted-foreground"))
    }

    fn nav_user() -> ui::SidebarMenuElement {
        let open = signal(false);
        let trigger = ui::sidebar_menu_button("")
            .label(None)
            .size(ui::SidebarMenuButtonSize::Lg)
            .in_trigger(true)
            .app_class(move || {
                cls(if open.get() {
                    "bg-sidebar-accent text-sidebar-accent-foreground"
                } else {
                    ""
                })
            })
            .child(avatar("h-8 w-8 rounded-lg grayscale"))
            .child(name_and_email())
            .child(ui::icon(Tabler::DotsVertical).app_class(cls("ml-auto size-4")));
        ui::sidebar_menu().child(
            ui::sidebar_menu_item().child(
                ui::dropdown_menu()
                    .side(Placement::Right)
                    .align(Align::End)
                    .side_offset(Points(4.0))
                    .content_class(cls("w-[272px] min-w-56 rounded-lg"))
                    .on_open_change(move |now: &bool| open.set(*now))
                    .trigger(trigger)
                    .child(
                        ui::dropdown_menu_label("").app_class(cls("p-0 font-normal")).child(
                            div("flex items-center gap-2 px-1 py-1.5 text-left text-sm")
                                .child(avatar("h-8 w-8 rounded-lg"))
                                .child(name_and_email()),
                        ),
                    )
                    .child(ui::dropdown_menu_separator())
                    .child(ui::dropdown_menu_item("Account").icon(Some(Tabler::UserCircle)))
                    .child(ui::dropdown_menu_item("Billing").icon(Some(Tabler::CreditCard)))
                    .child(ui::dropdown_menu_item("Notifications").icon(Some(Tabler::Notification)))
                    .child(ui::dropdown_menu_separator())
                    .child(ui::dropdown_menu_item("Log out").icon(Some(Tabler::Logout))),
            ),
        )
    }
}

mod row_order {
    use nsh_core::prelude::*;

    use super::sections::Section;

    pub const ROW_HEIGHT: f32 = 53.0;

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Lift {
        from: usize,
        by: f32,
    }

    #[derive(Clone, Copy)]
    pub struct RowOrder {
        rows: Signal<Vec<Section>>,
        lift: Signal<Option<Lift>>,
    }

    impl RowOrder {
        pub fn new(rows: Signal<Vec<Section>>) -> Self {
            Self { rows, lift: signal(None) }
        }

        pub fn grip(self, page: Vec<&'static str>, at: usize, handle: impl IntoElement) -> View {
            let drag = move |event: &ResponderEvent| {
                let by = event.gesture.delta.y.0;
                self.lift.set(Some(Lift { from: at, by }));
            };
            let length = page.len();
            view()
                .claim_touches(TouchClaim::on_start().ask(|request: &ClaimRequest| request.claim()))
                .keep_touches(true)
                .on_responder_grant(drag)
                .on_responder_move(drag)
                .on_responder_release(move |event: &ResponderEvent| {
                    let to = landing(at, event.gesture.delta.y.0, length);
                    self.lift.set(None);
                    if to != at {
                        self.rows.update(|rows| move_row(rows, page[at], page[to]));
                    }
                })
                .on_responder_terminate(move |_: &ResponderEvent| self.lift.set(None))
                .child(handle)
        }

        pub fn row(self, at: usize, length: usize, row: impl IntoElement) -> View {
            let lifted = move || self.lift.get().is_some_and(|lift| lift.from == at);
            view()
                .app_class(move || {
                    Some(SharedString::from(match (self.lift.get().is_some(), lifted()) {
                        (_, true) => "relative z-10 bg-background opacity-80",
                        (true, false) => "relative z-0 transition-transform duration-200",
                        (false, false) => "relative z-0",
                    }))
                })
                .translate_y(move || {
                    DefiniteLength::from(px(self.lift.get().map_or(0.0, |lift| offset(lift, at, length))))
                })
                .child(row)
        }
    }

    fn landing(from: usize, by: f32, length: usize) -> usize {
        let last = length.saturating_sub(1) as f32;
        (from as f32 + by / ROW_HEIGHT).round().clamp(0.0, last) as usize
    }

    fn offset(lift: Lift, at: usize, length: usize) -> f32 {
        let to = landing(lift.from, lift.by, length);
        if at == lift.from {
            lift.by
        } else if lift.from < at && at <= to {
            -ROW_HEIGHT
        } else if to <= at && at < lift.from {
            ROW_HEIGHT
        } else {
            0.0
        }
    }

    fn move_row(rows: &mut Vec<Section>, id: &str, onto: &str) {
        let position = |id: &str| rows.iter().position(|row| row.id == id);
        if let (Some(from), Some(to)) = (position(id), position(onto)) {
            let row = rows.remove(from);
            rows.insert(to, row);
        }
    }
}

mod section_cards {
    use nsh_core::prelude::*;
    use nsh_icon::Icon;
    use nsh_icon_tabler::Tabler;
    use nsh_shadcn as ui;

    use super::{cls, div, span};

    struct Metric {
        name: &'static str,
        value: &'static str,
        change: &'static str,
        trend: Icon,
        summary: &'static str,
        detail: &'static str,
    }

    const METRICS: [Metric; 4] = [
        Metric {
            name: "Total Revenue",
            value: "$1,250.00",
            change: "+12.5%",
            trend: Tabler::TrendingUp,
            summary: "Trending up this month",
            detail: "Visitors for the last 6 months",
        },
        Metric {
            name: "New Customers",
            value: "1,234",
            change: "-20%",
            trend: Tabler::TrendingDown,
            summary: "Down 20% this period",
            detail: "Acquisition needs attention",
        },
        Metric {
            name: "Active Accounts",
            value: "45,678",
            change: "+12.5%",
            trend: Tabler::TrendingUp,
            summary: "Strong user retention",
            detail: "Engagement exceed targets",
        },
        Metric {
            name: "Growth Rate",
            value: "4.5%",
            change: "+4.5%",
            trend: Tabler::TrendingUp,
            summary: "Steady performance increase",
            detail: "Meets growth projections",
        },
    ];

    pub fn section_cards() -> View {
        div("grid grid-cols-1 gap-4 px-4 lg:px-6 @xl/main:grid-cols-2 @5xl/main:grid-cols-4")
            .children(METRICS.iter().map(metric_card))
    }

    fn metric_card(metric: &Metric) -> ui::CardElement {
        ui::card()
            .app_class(cls("@container/card bg-gradient-to-t from-primary/5 to-primary/0 shadow-xs"))
            .child(
                ui::card_header()
                    .child(ui::card_description(metric.name))
                    .child(ui::card_title(metric.value).app_class(cls(
                        "text-2xl leading-8 font-semibold tabular-nums @[250px]/card:text-3xl @[250px]/card:leading-9",
                    )))
                    .action(ui::card_action().child(ui::badge(metric.change).outline().icon(Some(metric.trend)))),
            )
            .child(
                ui::card_footer()
                    .app_class(cls("flex-col items-start gap-1.5 text-sm"))
                    .child(
                        div("flex gap-2 font-medium")
                            .child(text(metric.summary))
                            .child(ui::icon(metric.trend).app_class(cls("size-4"))),
                    )
                    .child(span(metric.detail, "text-muted-foreground")),
            )
    }
}

mod section_drawer {
    use nsh_base::plot::AreaY0;
    use nsh_core::element::{RowAccessor, Rows};
    use nsh_core::prelude::*;
    use nsh_icon_tabler::Tabler;
    use nsh_shadcn as ui;

    use super::{cls, div, span};
    use super::sections::Section;

    const MONTHS: [&str; 6] = ["January", "February", "March", "April", "May", "June"];
    const DESKTOP: [f64; 6] = [186.0, 305.0, 237.0, 73.0, 209.0, 214.0];
    const MOBILE: [f64; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

    const KINDS: [&str; 8] = [
        "Table of Contents",
        "Executive Summary",
        "Technical Approach",
        "Design",
        "Capabilities",
        "Focus Documents",
        "Narrative",
        "Cover Page",
    ];
    const STATUSES: [&str; 3] = ["Done", "In Progress", "Not Started"];
    const REVIEWERS: [&str; 3] = ["Eddie Lake", "Jamik Tashpulatov", "Emily Whalen"];

    pub fn section_link(section: Section) -> ui::DrawerElement {
        ui::drawer()
            .trigger(
                ui::button(section.header)
                    .link()
                    .app_class(cls("w-fit px-0 text-left text-foreground")),
            )
            .child(
                ui::drawer_content()
                    .right()
                    .class(cls("whitespace-normal"))
                    .child(
                        ui::drawer_header()
                            .app_class(cls("gap-1"))
                            .child(ui::drawer_title(section.header))
                            .child(ui::drawer_description("Showing total visitors for the last 6 months")),
                    )
                    .child(
                        scroll().app_class(cls("min-h-0 shrink")).child(
                            div("flex flex-col gap-4 px-4 text-sm")
                                .child(chart())
                                .child(ui::separator())
                                .child(trend())
                                .child(ui::separator())
                                .child(form(section)),
                        ),
                    )
                    .child(
                        ui::drawer_footer()
                            .child(ui::button("Submit"))
                            .child(ui::drawer_close(ui::button("Done").outline().app_class(cls("w-full")))),
                    ),
            )
    }

    fn trend() -> View {
        div("grid gap-2")
            .child(
                div("flex gap-2 leading-none font-medium")
                    .child(text("Trending up by 5.2% this month"))
                    .child(ui::icon(Tabler::TrendingUp).app_class(cls("size-4"))),
            )
            .child(span(
                "Showing total visitors for the last 6 months. This is just some random text to test the layout. \
                 It spans multiple lines and should wrap around.",
                "text-muted-foreground",
            ))
    }

    fn chart() -> ui::ChartContainerElement {
        let total = MOBILE.iter().zip(DESKTOP).map(|(mobile, desktop)| mobile + desktop).collect();
        ui::chart_container(vec![
            ui::ChartConfigItem::new("mobile", "Mobile", "primary"),
            ui::ChartConfigItem::new("desktop", "Desktop", "primary"),
        ])
        .data(Rows::from_columns(
            MONTHS.len(),
            [
                ("mobile".into(), MOBILE.to_vec()),
                ("desktop".into(), DESKTOP.to_vec()),
                ("total".into(), total),
            ],
        ))
        .labels(MONTHS.map(SharedString::from).to_vec())
        .y_scale(Some(ui::chart_linear_scale(0.0, 600.0)))
        .grid(vec![0.0, 150.0, 300.0, 450.0, 600.0])
        .cursor(false)
        .accessibility_label(Some("Visitors by month".into()))
        .child(ui::chart_area("mobile", "primary").app_class(cls("fill-primary/60 stroke-primary")))
        .child(ui::chart_area("total", "primary").y0(Some(AreaY0::Row(RowAccessor::key("mobile")))))
    }

    fn labeled(label: &'static str, control: impl IntoElement) -> View {
        div("flex flex-col gap-3").child(ui::label(label)).child(control)
    }

    fn input(name: &'static str, value: &'static str) -> ui::InputElement {
        ui::input()
            .default_value(Some(value.into()))
            .accessibility_label(Some(name.into()))
    }

    fn select(name: &'static str, placeholder: &'static str, value: &str, options: &[&'static str]) -> ui::SelectElement {
        let known = options.iter().find(|option| **option == value);
        ui::select(options.iter().map(|option| ui::SelectItem::new(*option, *option)).collect())
            .placeholder(Some(placeholder.into()))
            .default_value(known.map(|option| SharedString::from(*option)))
            .accessibility_label(Some(name.into()))
            .app_class(cls("w-full"))
    }

    fn form(section: Section) -> View {
        div("flex flex-col gap-4")
            .child(labeled("Header", input("Header", section.header)))
            .child(
                div("grid grid-cols-2 gap-4")
                    .child(labeled("Type", select("Type", "Select a type", section.kind, &KINDS)))
                    .child(labeled(
                        "Status",
                        select("Status", "Select a status", section.status, &STATUSES),
                    )),
            )
            .child(
                div("grid grid-cols-2 gap-4")
                    .child(labeled("Target", input("Target", section.target)))
                    .child(labeled("Limit", input("Limit", section.limit))),
            )
            .child(labeled(
                "Reviewer",
                select("Reviewer", "Select a reviewer", section.reviewer, &REVIEWERS),
            ))
    }
}

mod sections {
    use nsh_shadcn as ui;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Section {
        pub id: &'static str,
        pub header: &'static str,
        pub kind: &'static str,
        pub status: &'static str,
        pub target: &'static str,
        pub limit: &'static str,
        pub reviewer: &'static str,
    }

    pub const ASSIGN_REVIEWER: &str = "Assign reviewer";

    impl Section {
        pub fn reviewer(&self) -> Option<&'static str> {
            (self.reviewer != ASSIGN_REVIEWER).then_some(self.reviewer)
        }
    }

    impl ui::DataTableRow for Section {
        fn id(&self) -> &str {
            self.id
        }

        fn value(&self, column: &str) -> ui::DataTableValue<'_> {
            ui::DataTableValue::Text(match column {
                "header" => self.header,
                "type" => self.kind,
                "status" => self.status,
                "target" => self.target,
                "limit" => self.limit,
                "reviewer" => self.reviewer,
                _ => return ui::DataTableValue::None,
            })
        }
    }

    type Row = [&'static str; 7];

    pub fn all() -> Vec<Section> {
        ROWS.iter()
            .map(|&[id, header, kind, status, target, limit, reviewer]| Section {
                id,
                header,
                kind,
                status,
                target,
                limit,
                reviewer,
            })
            .collect()
    }

    const ROWS: [Row; 68] = [
        ["1", "Cover page", "Cover page", "In Process", "18", "5", "Eddie Lake"],
        ["2", "Table of contents", "Table of contents", "Done", "29", "24", "Eddie Lake"],
        ["3", "Executive summary", "Narrative", "Done", "10", "13", "Eddie Lake"],
        ["4", "Technical approach", "Narrative", "Done", "27", "23", "Jamik Tashpulatov"],
        ["5", "Design", "Narrative", "In Process", "2", "16", "Jamik Tashpulatov"],
        ["6", "Capabilities", "Narrative", "In Process", "20", "8", "Jamik Tashpulatov"],
        ["7", "Integration with existing systems", "Narrative", "In Process", "19", "21", "Jamik Tashpulatov"],
        ["8", "Innovation and Advantages", "Narrative", "Done", "25", "26", "Assign reviewer"],
        ["9", "Overview of EMR's Innovative Solutions", "Technical content", "Done", "7", "23", "Assign reviewer"],
        ["10", "Advanced Algorithms and Machine Learning", "Narrative", "Done", "30", "28", "Assign reviewer"],
        ["11", "Adaptive Communication Protocols", "Narrative", "Done", "9", "31", "Assign reviewer"],
        ["12", "Advantages Over Current Technologies", "Narrative", "Done", "12", "0", "Assign reviewer"],
        ["13", "Past Performance", "Narrative", "Done", "22", "33", "Assign reviewer"],
        ["14", "Customer Feedback and Satisfaction Levels", "Narrative", "Done", "15", "34", "Assign reviewer"],
        ["15", "Implementation Challenges and Solutions", "Narrative", "Done", "3", "35", "Assign reviewer"],
        ["16", "Security Measures and Data Protection Policies", "Narrative", "In Process", "6", "36", "Assign reviewer"],
        ["17", "Scalability and Future Proofing", "Narrative", "Done", "4", "37", "Assign reviewer"],
        ["18", "Cost-Benefit Analysis", "Plain language", "Done", "14", "38", "Assign reviewer"],
        ["19", "User Training and Onboarding Experience", "Narrative", "Done", "17", "39", "Assign reviewer"],
        ["20", "Future Development Roadmap", "Narrative", "Done", "11", "40", "Assign reviewer"],
        ["21", "System Architecture Overview", "Technical content", "In Process", "24", "18", "Maya Johnson"],
        ["22", "Risk Management Plan", "Narrative", "Done", "15", "22", "Carlos Rodriguez"],
        ["23", "Compliance Documentation", "Legal", "In Process", "31", "27", "Sarah Chen"],
        ["24", "API Documentation", "Technical content", "Done", "8", "12", "Raj Patel"],
        ["25", "User Interface Mockups", "Visual", "In Process", "19", "25", "Leila Ahmadi"],
        ["26", "Database Schema", "Technical content", "Done", "22", "20", "Thomas Wilson"],
        ["27", "Testing Methodology", "Technical content", "In Process", "17", "14", "Assign reviewer"],
        ["28", "Deployment Strategy", "Narrative", "Done", "26", "30", "Eddie Lake"],
        ["29", "Budget Breakdown", "Financial", "In Process", "13", "16", "Jamik Tashpulatov"],
        ["30", "Market Analysis", "Research", "Done", "29", "32", "Sophia Martinez"],
        ["31", "Competitor Comparison", "Research", "In Process", "21", "19", "Assign reviewer"],
        ["32", "Maintenance Plan", "Technical content", "Done", "16", "23", "Alex Thompson"],
        ["33", "User Personas", "Research", "In Process", "27", "24", "Nina Patel"],
        ["34", "Accessibility Compliance", "Legal", "Done", "18", "21", "Assign reviewer"],
        ["35", "Performance Metrics", "Technical content", "In Process", "23", "26", "David Kim"],
        ["36", "Disaster Recovery Plan", "Technical content", "Done", "14", "17", "Jamik Tashpulatov"],
        ["37", "Third-party Integrations", "Technical content", "In Process", "25", "28", "Eddie Lake"],
        ["38", "User Feedback Summary", "Research", "Done", "20", "15", "Assign reviewer"],
        ["39", "Localization Strategy", "Narrative", "In Process", "12", "19", "Maria Garcia"],
        ["40", "Mobile Compatibility", "Technical content", "Done", "28", "31", "James Wilson"],
        ["41", "Data Migration Plan", "Technical content", "In Process", "19", "22", "Assign reviewer"],
        ["42", "Quality Assurance Protocols", "Technical content", "Done", "30", "33", "Priya Singh"],
        ["43", "Stakeholder Analysis", "Research", "In Process", "11", "14", "Eddie Lake"],
        ["44", "Environmental Impact Assessment", "Research", "Done", "24", "27", "Assign reviewer"],
        ["45", "Intellectual Property Rights", "Legal", "In Process", "17", "20", "Sarah Johnson"],
        ["46", "Customer Support Framework", "Narrative", "Done", "22", "25", "Jamik Tashpulatov"],
        ["47", "Version Control Strategy", "Technical content", "In Process", "15", "18", "Assign reviewer"],
        ["48", "Continuous Integration Pipeline", "Technical content", "Done", "26", "29", "Michael Chen"],
        ["49", "Regulatory Compliance", "Legal", "In Process", "13", "16", "Assign reviewer"],
        ["50", "User Authentication System", "Technical content", "Done", "28", "31", "Eddie Lake"],
        ["51", "Data Analytics Framework", "Technical content", "In Process", "21", "24", "Jamik Tashpulatov"],
        ["52", "Cloud Infrastructure", "Technical content", "Done", "16", "19", "Assign reviewer"],
        ["53", "Network Security Measures", "Technical content", "In Process", "29", "32", "Lisa Wong"],
        ["54", "Project Timeline", "Planning", "Done", "14", "17", "Eddie Lake"],
        ["55", "Resource Allocation", "Planning", "In Process", "27", "30", "Assign reviewer"],
        ["56", "Team Structure and Roles", "Planning", "Done", "20", "23", "Jamik Tashpulatov"],
        ["57", "Communication Protocols", "Planning", "In Process", "15", "18", "Assign reviewer"],
        ["58", "Success Metrics", "Planning", "Done", "30", "33", "Eddie Lake"],
        ["59", "Internationalization Support", "Technical content", "In Process", "23", "26", "Jamik Tashpulatov"],
        ["60", "Backup and Recovery Procedures", "Technical content", "Done", "18", "21", "Assign reviewer"],
        ["61", "Monitoring and Alerting System", "Technical content", "In Process", "25", "28", "Daniel Park"],
        ["62", "Code Review Guidelines", "Technical content", "Done", "12", "15", "Eddie Lake"],
        ["63", "Documentation Standards", "Technical content", "In Process", "27", "30", "Jamik Tashpulatov"],
        ["64", "Release Management Process", "Planning", "Done", "22", "25", "Assign reviewer"],
        ["65", "Feature Prioritization Matrix", "Planning", "In Process", "19", "22", "Emma Davis"],
        ["66", "Technical Debt Assessment", "Technical content", "Done", "24", "27", "Eddie Lake"],
        ["67", "Capacity Planning", "Planning", "In Process", "21", "24", "Jamik Tashpulatov"],
        ["68", "Service Level Agreements", "Legal", "Done", "26", "29", "Assign reviewer"],
    ];
}

mod sections_table {
    use std::time::Duration;

    use nsh_core::prelude::*;
    use nsh_icon::Icon;
    use nsh_icon_tabler::Tabler;
    use nsh_shadcn as ui;

    use super::{cls, div, span};
    use super::row_order::RowOrder;
    use super::section_drawer::section_link;
    use super::sections::{self, Section};

    const VIEWS: [(&str, &str, &str); 4] = [
        ("outline", "Outline", ""),
        ("past-performance", "Past Performance", "3"),
        ("key-personnel", "Key Personnel", "2"),
        ("focus-documents", "Focus Documents", ""),
    ];

    const HIDEABLE: [&str; 5] = ["type", "status", "target", "limit", "reviewer"];
    const PAGE_SIZES: [usize; 5] = [10, 20, 30, 40, 50];
    const ASSIGNABLE: [&str; 2] = ["Eddie Lake", "Jamik Tashpulatov"];

    const AMOUNT_INPUT: &str = "h-8 w-16 border-transparent bg-transparent text-right shadow-none \
        hover:bg-input/30 focus-visible:border focus-visible:bg-background dark:bg-transparent \
        dark:hover:bg-input/30 dark:focus-visible:bg-input/30";

    #[derive(Clone, Copy)]
    struct Table {
        rows: Signal<Vec<Section>>,
        state: Signal<ui::DataTableState>,
    }

    impl Table {
        fn read<R>(self, read: impl FnOnce(&ui::DataTableState, &[Section]) -> R) -> R {
            self.rows.with(|rows| self.state.with(|state| read(state, rows)))
        }

        fn change(self, change: impl FnOnce(&mut ui::DataTableState, &[Section])) {
            self.rows.with(|rows| self.state.update(|state| change(state, rows)));
        }
    }

    pub fn sections_table() -> ui::TabsElement {
        let table = Table {
            rows: signal(sections::all()),
            state: signal(ui::DataTableState::new()),
        };
        let shown = signal(SharedString::from(VIEWS[0].0));
        ui::tabs(VIEWS[0].0)
            .value(move || Some(shown.get()))
            .on_value_change(move |now: &SharedString| shown.set(now.clone()))
            .app_class(cls("w-full flex-col justify-start gap-6"))
            .child(
                div("flex items-center justify-between px-4 lg:px-6")
                    .child(view_select(shown))
                    .child(view_tabs())
                    .child(
                        div("flex items-center gap-2")
                            .child(column_menu(table))
                            .child(add_section()),
                    ),
            )
            .child(
                ui::tabs_content(VIEWS[0].0)
                    .app_class(cls("relative flex-col gap-4 px-4 lg:px-6"))
                    .child(
                        div("overflow-hidden rounded-lg border border-border").child(
                            scroll().horizontal().test_id("sections").child(
                                ui::table()
                                    .app_class(cls("w-full min-w-[1000px]"))
                                    .child(header(table))
                                    .child(body(table)),
                            ),
                        ),
                    )
                    .child(footer(table)),
            )
            .children(VIEWS[1..].iter().map(|(value, _, _)| {
                ui::tabs_content(*value)
                    .app_class(cls("flex-col px-4 lg:px-6"))
                    .child(div("aspect-video w-full flex-1 rounded-lg border border-dashed border-border"))
            }))
    }

    fn view_select(shown: Signal<SharedString>) -> ui::SelectElement {
        ui::select(VIEWS.map(|(value, label, _)| ui::SelectItem::new(value, label)).to_vec())
            .size(ui::SelectSize::Sm)
            .placeholder(Some("Select a view".into()))
            .value(move || ui::SelectValue::Controlled(Some(shown.get())))
            .on_value_change(move |now: &Option<SharedString>| shown.set(now.clone().unwrap_or_default()))
            .accessibility_label(Some("View".into()))
            .app_class(cls("flex w-fit @4xl/main:hidden"))
    }

    fn view_tabs() -> ui::TabsListElement {
        ui::tabs_list()
            .app_class(cls("hidden @4xl/main:flex"))
            .children(VIEWS.map(|(value, label, count)| {
                let tab = ui::tabs_trigger(value, label);
                if count.is_empty() {
                    return tab;
                }
                tab.child(
                    ui::badge(count)
                        .secondary()
                        .app_class(cls("size-5 rounded-full bg-muted-foreground/30 px-1")),
                )
            }))
    }

    fn column_menu(table: Table) -> ui::DropdownMenuElement {
        ui::dropdown_menu()
            .align_end()
            .content_class(cls("w-56"))
            .trigger(
                ui::dropdown_menu_trigger("")
                    .label(None)
                    .outline()
                    .size(ui::ButtonSize::Sm)
                    .icon(Some(Tabler::LayoutColumns))
                    .child(span("Customize Columns", "hidden lg:flex"))
                    .child(span("Columns", "lg:hidden"))
                    .child(ui::icon(Tabler::ChevronDown).app_class(cls("size-4"))),
            )
            .children(HIDEABLE.map(|column| {
                ui::dropdown_menu_checkbox_item(column)
                    .app_class(cls("capitalize"))
                    .checked(move || table.state.with(|state| state.is_visible(column)))
                    .on_checked_change(move |on: &bool| {
                        table.state.update(|state| state.toggle_visibility(column, *on));
                    })
            }))
    }

    fn add_section() -> ui::ButtonElement {
        ui::button("")
            .label(None)
            .accessibility_label(Some("Add Section".into()))
            .outline()
            .sm()
            .icon(Some(Tabler::Plus))
            .child(span("Add Section", "hidden lg:flex"))
    }

    fn column_width(column: &str) -> &'static str {
        match column {
            "drag" => "w-11 shrink-0",
            "select" => "w-6 shrink-0",
            "type" => "w-36 shrink-0",
            "status" => "w-[106px] shrink-0",
            "target" | "limit" => "w-20 shrink-0",
            "reviewer" => "w-42 shrink-0",
            "actions" => "w-12 shrink-0",
            _ => "min-w-[306px] flex-1",
        }
    }

    fn header_cell(column: &'static str, label: &'static str) -> ui::TableHeadElement {
        ui::table_head(label).app_class(cls(column_width(column)))
    }

    fn cell(column: &'static str, content: impl IntoElement) -> ui::TableCellElement {
        ui::table_cell("").text(None).app_class(cls(column_width(column))).child(content)
    }

    fn header(table: Table) -> ui::TableHeaderElement {
        let columns = computed(move || HIDEABLE.map(|column| table.state.with(|state| state.is_visible(column))));
        ui::table_header().app_class(cls("bg-muted")).child(dynamic(move || {
            let mut row = ui::table_row()
                .child(header_cell("drag", ""))
                .child(
                    header_cell("select", "").app_class(cls("w-6 shrink-0 pr-0")).child(
                        div("flex items-center justify-center").child(
                            ui::checkbox()
                                .accessibility_label(Some("Select all".into()))
                                .checked(move || Some(table.read(|state, rows| state.all_page_rows_selected(rows))))
                                .on_checked_change(move |on: &bool| {
                                    table.change(|state, rows| state.toggle_all_page_rows_selected(rows, *on));
                                }),
                        ),
                    ),
                )
                .child(header_cell("header", "Header"));
            for (column, visible) in HIDEABLE.into_iter().zip(columns.get()) {
                if visible {
                    row = row.child(match column {
                        "type" => header_cell(column, "Section Type"),
                        "status" => header_cell(column, "Status"),
                        "target" => header_cell(column, "Target").app_class(cls("w-20 shrink-0 text-right")),
                        "limit" => header_cell(column, "Limit").app_class(cls("w-20 shrink-0 text-right")),
                        _ => header_cell(column, "Reviewer"),
                    });
                }
            }
            row.child(header_cell("actions", "")).into_element()
        }))
    }

    fn body(table: Table) -> ui::TableBodyElement {
        let order = RowOrder::new(table.rows);
        let shape = computed(move || {
            table.read(|state, rows| {
                let page: Vec<Section> = state.page_rows(rows).into_iter().copied().collect();
                (page, HIDEABLE.map(|column| state.is_visible(column)))
            })
        });
        ui::table_body().child(dynamic(move || {
            let (page, visible) = shape.get();
            let ids: Vec<&'static str> = page.iter().map(|section| section.id).collect();
            view()
                .children(page.iter().enumerate().map(|(at, section)| {
                    let grip = order.grip(ids.clone(), at, drag_handle());
                    order.row(at, ids.len(), section_row(table, *section, visible, grip))
                }))
                .into_element()
        }))
    }

    fn drag_handle() -> ui::ButtonElement {
        ui::button("")
            .label(None)
            .accessibility_label(Some("Drag to reorder".into()))
            .ghost()
            .size_icon()
            .app_class(cls("size-7 text-muted-foreground hover:bg-transparent"))
            .child(ui::icon(Tabler::GripVertical).app_class(cls("size-3 text-muted-foreground")))
    }

    fn section_row(
        table: Table,
        section: Section,
        visible: [bool; HIDEABLE.len()],
        grip: View,
    ) -> ui::TableRowElement {
        let selected = move || table.state.with(|state| state.is_selected(section.id));
        let mut row = ui::table_row()
            .selected(selected)
            .child(cell("drag", grip))
            .child(
                cell(
                    "select",
                    div("flex items-center justify-center").child(
                        ui::checkbox()
                            .accessibility_label(Some("Select row".into()))
                            .checked(move || Some(selected()))
                            .on_checked_change(move |on: &bool| {
                                table.state.update(|state| state.toggle_selected(section.id, *on));
                            }),
                    ),
                )
                .app_class(cls("w-6 shrink-0 pr-0")),
            )
            .child(cell("header", section_link(section)));
        for (column, visible) in HIDEABLE.into_iter().zip(visible) {
            if visible {
                row = row.child(match column {
                    "type" => cell(column, kind_badge(section)),
                    "status" => cell(column, status_badge(section)),
                    "target" => cell(column, amount(section, "Target", section.target)),
                    "limit" => cell(column, amount(section, "Limit", section.limit)),
                    _ => cell(column, reviewer(section)),
                });
            }
        }
        row.child(cell("actions", row_menu()))
    }

    fn kind_badge(section: Section) -> View {
        div("w-32").child(ui::badge(section.kind).outline().app_class(cls("px-1.5 text-muted-foreground")))
    }

    fn status_badge(section: Section) -> ui::BadgeElement {
        let icon = if section.status == "Done" {
            ui::icon(Tabler::CircleCheckFilled).app_class(cls("size-3 text-green-500 dark:text-green-400"))
        } else {
            ui::icon(Tabler::Loader).app_class(cls("size-3"))
        };
        ui::badge("")
            .label(None)
            .outline()
            .app_class(cls("px-1.5 text-muted-foreground"))
            .child(icon)
            .child(text(section.status))
    }

    fn amount(section: Section, name: &'static str, value: &'static str) -> ui::InputElement {
        ui::input()
            .default_value(Some(value.into()))
            .accessibility_label(Some(name.into()))
            .on_submit(move |_: &SharedString| save(section))
            .app_class(cls(AMOUNT_INPUT))
    }

    fn save(section: Section) {
        let saving = ui::toast(format!("Saving {}", section.header)).loading().show();
        set_timeout(Duration::from_secs(1), move || {
            ui::toast("Done").success().id(saving).show();
        });
    }

    fn reviewer(section: Section) -> AnyElement {
        match section.reviewer() {
            Some(name) => text(name).into_element(),
            None => ui::select(ASSIGNABLE.map(|name| ui::SelectItem::new(name, name)).to_vec())
                .size(ui::SelectSize::Sm)
                .placeholder(Some(sections::ASSIGN_REVIEWER.into()))
                .accessibility_label(Some("Reviewer".into()))
                .app_class(cls("w-38"))
                .into_element(),
        }
    }

    fn row_menu() -> ui::DropdownMenuElement {
        ui::dropdown_menu()
            .align_end()
            .content_class(cls("w-32"))
            .trigger(
                view()
                    .label("Open menu")
                    .cursor_pointer()
                    .app_class(Some(SharedString::from(format!(
                        "{} flex size-8 text-muted-foreground",
                        ui::button_variants(ui::ButtonVariant::Ghost, ui::ButtonSize::Icon)
                    ))))
                    .child(ui::icon(Tabler::DotsVertical).app_class(cls("size-4"))),
            )
            .child(ui::dropdown_menu_item("Edit"))
            .child(ui::dropdown_menu_item("Make a copy"))
            .child(ui::dropdown_menu_item("Favorite"))
            .child(ui::dropdown_menu_separator())
            .child(ui::dropdown_menu_item("Delete").destructive())
    }

    fn footer(table: Table) -> View {
        let page_size = move || table.state.with(|state| state.page_size().to_string());
        div("flex items-center justify-between px-4")
            .child(span(
                move || {
                    SharedString::from(table.read(|state, rows| {
                        format!(
                            "{} of {} row(s) selected.",
                            state.filtered_selected_count(rows),
                            state.filtered_rows(rows).len()
                        )
                    }))
                },
                "hidden flex-1 text-sm text-muted-foreground lg:flex",
            ))
            .child(
                div("flex w-full items-center gap-8 lg:w-fit")
                    .child(
                        div("hidden items-center gap-2 lg:flex")
                            .child(ui::label("Rows per page").app_class(cls("text-sm font-medium")))
                            .child(
                                ui::select(
                                    PAGE_SIZES
                                        .map(|size| ui::SelectItem::new(size.to_string(), size.to_string()))
                                        .to_vec(),
                                )
                                .size(ui::SelectSize::Sm)
                                .value(move || ui::SelectValue::Controlled(Some(page_size().into())))
                                .on_value_change(move |now: &Option<SharedString>| {
                                    if let Some(size) = now.as_ref().and_then(|size| size.parse().ok()) {
                                        table.state.set(table.state.get_untracked().with_page_size(size));
                                    }
                                })
                                .accessibility_label(Some("Rows per page".into()))
                                .app_class(cls("w-20")),
                            ),
                    )
                    .child(span(
                        move || {
                            SharedString::from(table.read(|state, rows| {
                                format!("Page {} of {}", state.page_index() + 1, state.page_count(rows))
                            }))
                        },
                        "flex w-fit items-center justify-center text-sm font-medium",
                    ))
                    .child(page_buttons(table)),
            )
    }

    fn page_button(name: &'static str, icon: Icon) -> ui::ButtonElement {
        ui::button("")
            .label(None)
            .accessibility_label(Some(name.into()))
            .outline()
            .size_icon()
            .icon(Some(icon))
    }

    fn page_buttons(table: Table) -> View {
        let at_start = move || !table.state.with(ui::DataTableState::can_previous_page);
        let at_end = move || !table.read(|state, rows| state.can_next_page(rows));
        div("ml-auto flex items-center gap-2 lg:ml-0")
            .child(
                page_button("Go to first page", Tabler::ChevronsLeft)
                    .app_class(cls("hidden size-8 lg:flex"))
                    .disabled(at_start)
                    .on_press(move || {
                        table.change(|state, _| {
                            while state.can_previous_page() {
                                state.previous_page();
                            }
                        });
                    }),
            )
            .child(
                page_button("Go to previous page", Tabler::ChevronLeft)
                    .app_class(cls("size-8"))
                    .disabled(at_start)
                    .on_press(move || table.change(|state, _| state.previous_page())),
            )
            .child(
                page_button("Go to next page", Tabler::ChevronRight)
                    .app_class(cls("size-8"))
                    .disabled(at_end)
                    .on_press(move || table.change(|state, rows| state.next_page(rows))),
            )
            .child(
                page_button("Go to last page", Tabler::ChevronsRight)
                    .app_class(cls("hidden size-8 lg:flex"))
                    .disabled(at_end)
                    .on_press(move || {
                        table.change(|state, rows| {
                            while state.can_next_page(rows) {
                                state.next_page(rows);
                            }
                        });
                    }),
            )
    }
}

mod site_header {
    use nsh_core::prelude::*;
    use nsh_shadcn as ui;

    use super::{cls, div, span};

    const SOURCE: &str = "https://github.com/shadcn-ui/ui/tree/main/apps/v4/app/(examples)/dashboard";

    pub fn site_header() -> View {
        div("flex h-12 shrink-0 items-center gap-2 border-b border-border transition ease-linear").child(
            div("flex w-full items-center gap-1 px-4 lg:gap-2 lg:px-6")
                .child(ui::sidebar_trigger().app_class(cls("-ml-1")))
                .child(ui::separator().vertical().app_class(cls("mx-2 h-4")))
                .child(span("Documents", "text-base font-medium"))
                .child(
                    div("ml-auto flex items-center gap-2").child(
                        ui::button("GitHub")
                            .ghost()
                            .sm()
                            .app_class(cls("hidden sm:flex dark:text-foreground"))
                            .on_press(|| {
                                drop(open_url(SOURCE));
                            }),
                    ),
                ),
        )
    }
}

mod visitors {
    #[derive(Clone, Debug, PartialEq)]
    pub struct Visitors {
        pub desktop: Vec<f64>,
        pub mobile: Vec<f64>,
        pub total: Vec<f64>,
        pub days: Vec<String>,
    }

    pub fn last(days: usize) -> Visitors {
        let start = DESKTOP_AND_MOBILE.len().saturating_sub(days + 1);
        let kept = &DESKTOP_AND_MOBILE[start..];
        let column = |of: fn(&(u16, u16)) -> u16| kept.iter().map(|row| f64::from(of(row))).collect();
        Visitors {
            desktop: column(|row| row.0),
            mobile: column(|row| row.1),
            total: column(|row| row.0 + row.1),
            days: (start..DESKTOP_AND_MOBILE.len()).map(day_name).collect(),
        }
    }

    const MONTHS_FROM_APRIL: [(&str, usize); 3] = [("Apr", 30), ("May", 31), ("Jun", 30)];

    fn day_name(since_april_first: usize) -> String {
        let mut day = since_april_first;
        for (month, length) in MONTHS_FROM_APRIL {
            if day < length {
                return format!("{month} {}", day + 1);
            }
            day -= length;
        }
        unreachable!("the data ends in June")
    }

    const DESKTOP_AND_MOBILE: [(u16, u16); 91] = [
        (222, 150), (97, 180), (167, 120), (242, 260), (373, 290), (301, 340), (245, 180), (409, 320),
        (59, 110), (261, 190), (327, 350), (292, 210), (342, 380), (137, 220), (120, 170), (138, 190),
        (446, 360), (364, 410), (243, 180), (89, 150), (137, 200), (224, 170), (138, 230), (387, 290),
        (215, 250), (75, 130), (383, 420), (122, 180), (315, 240), (454, 380), (165, 220), (293, 310),
        (247, 190), (385, 420), (481, 390), (498, 520), (388, 300), (149, 210), (227, 180), (293, 330),
        (335, 270), (197, 240), (197, 160), (448, 490), (473, 380), (338, 400), (499, 420), (315, 350),
        (235, 180), (177, 230), (82, 140), (81, 120), (252, 290), (294, 220), (201, 250), (213, 170),
        (420, 460), (233, 190), (78, 130), (340, 280), (178, 230), (178, 200), (470, 410), (103, 160),
        (439, 380), (88, 140), (294, 250), (323, 370), (385, 320), (438, 480), (155, 200), (92, 150),
        (492, 420), (81, 130), (426, 380), (307, 350), (371, 310), (475, 520), (107, 170), (341, 290),
        (408, 450), (169, 210), (317, 270), (480, 530), (132, 180), (141, 190), (434, 380), (448, 490),
        (149, 200), (103, 160), (446, 400),
    ];
}

mod visitors_chart {
    use nsh_base::plot::{AreaElement, AreaY0};
    use nsh_core::element::{RowAccessor, Rows};
    use nsh_core::prelude::*;
    use nsh_shadcn as ui;

    use super::{cls, div, span};
    use super::visitors::{self, Visitors};

    const RANGES: [(&str, &str, usize); 3] = [
        ("90d", "Last 3 months", 90),
        ("30d", "Last 30 days", 30),
        ("7d", "Last 7 days", 7),
    ];

    const PLOT_MARGIN: f32 = 5.0;
    const TICK_GAP: f32 = 32.0;

    pub fn visitors_chart() -> ui::CardElement {
        let range = signal(SharedString::from(RANGES[0].0));
        ui::card()
            .app_class(cls("@container/card"))
            .child(
                ui::card_header()
                    .child(ui::card_title("Total Visitors"))
                    .child(
                        view()
                            .child(span(
                                "Total for the last 3 months",
                                "hidden text-sm text-muted-foreground @[540px]/card:flex",
                            ))
                            .child(span("Last 3 months", "text-sm text-muted-foreground @[540px]/card:hidden")),
                    )
                    .action(ui::card_action().child(range_toggles(range)).child(range_select(range))),
            )
            .child(
                ui::card_content()
                    .app_class(cls("px-2 pt-4 sm:px-6 sm:pt-6"))
                    .child(chart(range)),
            )
    }

    fn range_toggles(range: Signal<SharedString>) -> ui::ToggleGroupElement {
        ui::toggle_group()
            .r#type(ui::ToggleGroupType::Single)
            .variant(ui::ToggleVariant::Outline)
            .value(move || Some(vec![range.get()]))
            .on_value_change(move |now: &Vec<SharedString>| range.set(now.first().cloned().unwrap_or_default()))
            .app_class(cls("hidden @[767px]/card:flex"))
            .children(RANGES.map(|(value, label, _)| {
                ui::toggle_group_item(value).label(Some(label.into())).app_class(cls("px-4"))
            }))
    }

    fn range_select(range: Signal<SharedString>) -> ui::SelectElement {
        ui::select(RANGES.map(|(value, label, _)| ui::SelectItem::new(value, label)).to_vec())
            .size(ui::SelectSize::Sm)
            .placeholder(Some(RANGES[0].1.into()))
            .value(move || ui::SelectValue::Controlled(Some(range.get()).filter(|r| !r.is_empty())))
            .on_value_change(move |now: &Option<SharedString>| range.set(now.clone().unwrap_or_default()))
            .accessibility_label(Some("Select a value".into()))
            .content_class(cls("rounded-xl"))
            .app_class(cls("flex w-40 @[767px]/card:hidden"))
    }

    fn chart(range: Signal<SharedString>) -> View {
        let width = signal(0.0_f32);
        let visitors = computed(move || {
            let days = RANGES.iter().find(|r| r.0 == range.get().as_ref()).map_or(RANGES[0].2, |r| r.2);
            visitors::last(days)
        });
        let step = move || visitors.with(|v| grid_step(v.total.iter().copied().fold(0.0, f64::max)));
        div("h-[250px] w-full")
            .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
            .child(
                ui::chart_container(vec![
                    ui::ChartConfigItem::new("mobile", "Mobile", "primary"),
                    ui::ChartConfigItem::new("desktop", "Desktop", "primary"),
                ])
                .data(move || visitors.with(stacked_rows))
                .labels(move || visitors.with(|v| v.days.iter().cloned().map(SharedString::from).collect::<Vec<_>>()))
                .x_axis_labels(move || Some(visitors.with(|v| axis_labels(&v.days, width.get()))))
                .y_scale(move || Some(ui::chart_linear_scale(0.0, step() * 4.0)))
                .grid(move || (0..=4).map(|line| f64::from(line) * step()).collect::<Vec<_>>())
                .cursor(false)
                .accessibility_label(Some("Visitors on mobile and desktop".into()))
                .app_class(cls("aspect-auto h-[250px] w-full"))
                .child(filled_area("mobile", "bg-linear-to-b from-primary/48 from-5% to-primary/6 to-95%"))
                .child(
                    filled_area("total", "bg-linear-to-b from-primary/60 from-5% to-primary/6 to-95%")
                        .y0(Some(AreaY0::Row(RowAccessor::key("mobile")))),
                ),
            )
    }

    fn filled_area(key: &'static str, fill: &'static str) -> AreaElement {
        ui::chart_area(key, "primary")
            .app_class(cls("fill-none stroke-primary"))
            .background_class(cls(fill))
    }

    fn stacked_rows(visitors: &Visitors) -> Rows {
        Rows::from_columns(
            visitors.days.len(),
            [
                ("mobile".into(), visitors.mobile.clone()),
                ("desktop".into(), visitors.desktop.clone()),
                ("total".into(), visitors.total.clone()),
            ],
        )
    }

    fn grid_step(highest: f64) -> f64 {
        (highest / 4.0 / 50.0).ceil().max(1.0) * 50.0
    }

    fn half_width(day: &str) -> f32 {
        let two_digits = if day.len() > "May 1".len() { 4.0 } else { 0.0 };
        let wide_month = if day.starts_with("May") { 2.0 } else { 0.0 };
        15.5 + two_digits + wide_month
    }

    fn axis_labels(days: &[String], width: f32) -> Vec<SharedString> {
        let step = (width - 2.0 * PLOT_MARGIN) / (days.len().max(2) - 1) as f32;
        let mut free_until = width;
        let mut labels = vec![SharedString::default(); days.len()];
        for (index, day) in days.iter().enumerate().rev() {
            let center = (PLOT_MARGIN + index as f32 * step).min(width - half_width(day));
            if center + half_width(day) <= free_until && center >= half_width(day) {
                labels[index] = day.clone().into();
                free_until = center - half_width(day) - TICK_GAP;
            }
        }
        labels
    }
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
