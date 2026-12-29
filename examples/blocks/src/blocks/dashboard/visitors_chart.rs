use nsh_base::plot::{AreaElement, AreaY0};
use nsh_core::element::{RowAccessor, Rows};
use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::super::{cls, div, span};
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

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(days: usize, width: f32) -> Vec<String> {
        axis_labels(&visitors::last(days).days, width)
            .into_iter()
            .filter(|label| !label.is_empty())
            .map(|label| label.to_string())
            .collect()
    }

    #[test]
    fn the_axis_keeps_the_days_recharts_keeps() {
        assert_eq!(
            shown(90, 886.0),
            [
                "Apr 4", "Apr 11", "Apr 19", "Apr 27", "May 5", "May 13", "May 21", "May 29", "Jun 6", "Jun 13",
                "Jun 21", "Jun 30"
            ]
        );
    }

    #[test]
    fn the_grid_holds_the_highest_day() {
        let highest = visitors::last(90).total.into_iter().fold(0.0, f64::max);
        assert_eq!(grid_step(highest), 300.0);
    }
}
