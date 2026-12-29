use nsh_core::prelude::*;
use nsh_icon::Icon;
use nsh_icon_tabler::Tabler;
use nsh_shadcn as ui;

use super::super::{cls, div, span};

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
