use nsh_base::plot::AreaY0;
use nsh_core::element::{RowAccessor, Rows};
use nsh_core::prelude::*;
use nsh_icon_tabler::Tabler;
use nsh_shadcn as ui;

use super::super::{cls, div, span};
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
