# Chart

> Beautiful charts. Built using Recharts. Copy and paste into your apps. shadcn/ui's Chart for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/chart/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/chart.rs · shadcn/ui: https://ui.shadcn.com/docs/components/chart · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn chart_page() -> View {
    let labels: Vec<SharedString> = MONTH_NAMES.iter().map(|m| SharedString::from(*m)).collect();
    let short: Vec<SharedString> = MONTH_NAMES.iter().map(|m| SharedString::from(&m[..3])).collect();
    let ticks = vec![0.0, 80.0, 160.0, 240.0, 320.0];
    let bars = ui::chart_container(vec![
        ui::ChartConfigItem::new("desktop", "Desktop", "chart-1"),
        ui::ChartConfigItem::new("mobile", "Mobile", "chart-2"),
    ])
    .data(chart_rows())
    .labels(labels.clone())
    .x_axis_labels(Some(short.clone()))
    .x_scale(Some(ui::chart_band_scale()))
    .y_scale(Some(ui::chart_linear_scale(0.0, 320.0)))
    .grid(ticks.clone())
    .legend(true)
    .accessibility_label(Some("Bar chart".into()))
    .app_class(Some("w-full".into()))
    .child(ui::chart_bar("desktop", "chart-1"))
    .child(ui::chart_bar("mobile", "chart-2"));
    let area = ui::chart_container(vec![ui::ChartConfigItem::new("desktop", "Desktop", "chart-1")])
        .data(chart_rows())
        .labels(labels)
        .x_axis_labels(Some(short))
        .y_scale(Some(ui::chart_linear_scale(0.0, 320.0)))
        .grid(ticks)
        .cursor(false)
        .tooltip_indicator(ui::ChartTooltipIndicator::Line)
        .margin_x(px(12.0))
        .accessibility_label(Some("Area chart".into()))
        .app_class(Some("w-full".into()))
        .child(ui::chart_area("desktop", "chart-1"));
    let item = ui::ChartTooltipItem::new;
    let tooltips = view()
        .flex_row()
        .items_start()
        .gap_8()
        .child(
            ui::chart_tooltip_content()
                .label(Some("Page Views".into()))
                .items(vec![item("Desktop", 186.0, "chart-1"), item("Mobile", 80.0, "chart-2")])
                .app_class(Some("w-[8rem]".into())),
        )
        .child(
            ui::chart_tooltip_content()
                .label(Some("Browser".into()))
                .hide_label(true)
                .indicator(ui::ChartTooltipIndicator::Dashed)
                .items(vec![item("Chrome", 1286.0, "chart-3"), item("Firefox", 1000.0, "chart-4")])
                .app_class(Some("w-[8rem]".into())),
        )
        .child(
            ui::chart_tooltip_content()
                .label(Some("Page Views".into()))
                .indicator(ui::ChartTooltipIndicator::Line)
                .items(vec![item("Desktop", 12486.0, "chart-3")])
                .app_class(Some("w-[9rem]".into())),
        )
        .child(
            ui::chart_tooltip_content()
                .label(Some("Browser".into()))
                .hide_label(true)
                .items(vec![item("Chrome", 1286.0, "chart-1")])
                .app_class(Some("w-[8rem]".into())),
        );
    view()
        .gap_8()
        .child(
            view()
                .flex_row()
                .gap_8()
                .child(section("Bar chart", div("w-[392px]").child(bars)))
                .child(section("Area chart", div("w-[392px]").child(area))),
        )
        .child(section("Tooltip", tooltips))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A chart's tooltip: its label and a row per series.
pub fn chart_tooltip_content() -> ChartTooltipContentElement;
/// A chart's legend.
pub fn chart_legend_content() -> ChartLegendContentElement;
/// A chart of `config`'s series: `chart_container(config).data(rows)..`.
pub fn chart_container(config: Vec<ChartConfigItem>) -> ChartContainerElement;
```

Also in Rust:

```rust
/// A band x scale laid out as recharts' `BarChart` lays its categories out (`barCategoryGap="10%"`, `barGap={4}`).
pub fn chart_band_scale() -> Scale;
/// A linear y scale from `low` to `high`.
pub fn chart_linear_scale(low: f64, high: f64) -> Scale;
/// recharts' `<Bar dataKey={key} fill="var(--color-…)" radius={4} />`.
pub fn chart_bar(key: impl Into<SharedString>, color: &str) -> nsh_base::plot::BarElement;
/// recharts' `<Area dataKey={key} type="natural" fill="var(--color-…)" fillOpacity={0.4} stroke="var(--color-…)" />`.
pub fn chart_area(key: impl Into<SharedString>, color: &str) -> nsh_base::plot::AreaElement;
/// recharts' `<Line dataKey={key} type="natural" stroke="var(--color-…)" strokeWidth={2} dot={false} />`.
pub fn chart_line(key: impl Into<SharedString>, color: &str) -> nsh_base::plot::LineElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Bar } from "nsh/base/plot";
import { ChartContainer } from "nsh-shadcn";

const rows = [
  { month: "January", desktop: 186, mobile: 80 },
  { month: "February", desktop: 305, mobile: 200 },
  { month: "March", desktop: 237, mobile: 120 },
];

export function ChartExample() {
  return (
    <ChartContainer
      class="w-full max-w-md"
      config={[
        { key: "desktop", label: "Desktop", color: "chart-1" },
        { key: "mobile", label: "Mobile", color: "chart-2" },
      ]}
      data={rows}
      labels={rows.map((row) => row.month)}
      xAxisLabels={rows.map((row) => row.month.slice(0, 3))}
      xScale={{ type: "band", paddingInner: 0.1, paddingOuter: 0.05, groupPadding: 0.04 }}
      yScale={{ type: "linear", domain: [0, 320] }}
      grid={[0, 80, 160, 240, 320]}
      legend
      accessibilityLabel="Visitors by month"
    >
      <Bar value="desktop" cornerRadii={4} class="fill-chart-1" />
      <Bar value="mobile" cornerRadii={4} class="fill-chart-2" />
    </ChartContainer>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### ChartTooltipContent

shadcn's ChartTooltipContent: the label and a row per series.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | What the rows are about (the month). |
| `items` | `ChartTooltipItem[]` | `Vec<ChartTooltipItem>` |  | The rows: each series' name, value and color. |
| `indicator` | `"dot" \| "line" \| "dashed"` | `ChartTooltipIndicator` | `"dot"` | `dot` (the default), `line` or `dashed`. |
| `hideLabel` | `boolean` | `bool` | `false` | No label. |
| `hideIndicator` | `boolean` | `bool` | `false` | No indicators. |

### ChartLegendContent

shadcn's ChartLegendContent: a swatch and the label of each series.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `items` | `ChartConfigItem[]` | `Vec<ChartConfigItem>` |  | The series; none: its chart's. |
| `verticalAlign` | `"top" \| "bottom"` | `ChartLegendAlign` | `"bottom"` | Over (`top`) or under (`bottom`, the default) the chart: which side its padding is on. |

### ChartContainer

shadcn's ChartContainer: a chart of its `config`'s series, with shadcn's grid, axis, tooltip and legend.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `config` | `ChartConfigItem[]` | `Vec<ChartConfigItem>` |  | The series (shadcn's `config`). |
| `data` | `T[]` | `Rows` |  | The rows (recharts' `data`): a column per series' `key`. |
| `labels` | `string[]` | `Vec<SharedString>` |  | What each row is (the month): the tooltip's label. |
| `xAxisLabels` | `string[] \| null` | `Option<Vec<SharedString>>` |  | The x axis' texts, one per row (`tickFormatter`'s); none: no axis. |
| `xScale` | `Scale \| null` | `Option<Scale>` |  | How the x axis places rows (a band per row for bars). |
| `yScale` | `Scale \| null` | `Option<Scale>` |  | How the y axis places values. |
| `grid` | `number[]` | `Vec<f64>` |  | The grid's lines along the y axis (`CartesianGrid vertical={false}`). |
| `tooltip` | `boolean` | `bool` | `true` | The tooltip, beside the pointer (default true). |
| `tooltipIndicator` | `"dot" \| "line" \| "dashed"` | `ChartTooltipIndicator` | `"dot"` | The tooltip's indicator. |
| `tooltipHideLabel` | `boolean` | `bool` | `false` | The tooltip has no label. |
| `cursor` | `boolean` | `bool` | `true` | The tooltip's cursor: a band over the row's bars, a line at its point (default true; recharts' `cursor`). |
| `legend` | `boolean` | `bool` | `false` | The legend under the chart. |
| `marginX` | `number` | `Points` | `5` | The chart's margin left and right (recharts' `margin`, default 5). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say of the chart. |
| `children` | `JSX.Element` | `.child(..)` |  | The marks: `chart_bar`, `chart_area`, `chart_line` or any of `nsh_base::plot`'s. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onHoverChange` | `(e: { index: number \| null }) => void` | `.on_hover_change(\|index: &Option<u32>\| ..)` | The pointer came over another row, or left (`None`). |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** A series of a chart: shadcn's `ChartConfig` entry. */
export interface ChartConfigItem {
  /** The field of the rows it shows (`desktop`). */
  key: string;

/** A row of a tooltip: recharts' payload entry. */
export interface ChartTooltipItem {
  /** What it is called. */
  name: string;

/** How an axis of a `Plot` places values: `point` places the rows in order, evenly from one edge to the other; `linear` places a number in proportion to where it lies in its `domain` (the extent of the two values; without one, the extent of what the plot draws); `band` gives each row a band of the axis, in order, for the bars drawn in it, or each category of its `domain` a band, for the cells placed in them (without one, the categories the plot's cells read, in the order met): `paddingInner` is the gap between bands and `paddingOuter` the gap at the ends (shares of a band, 0 by default), `maxBandWidth` the widest a band may be (points), `bandCount` the bands the axis is laid out for when more than the rows, and `groupPadding` the gap between the bars side by side in a band (a share of a bar's place). `reverse` runs the axis from its other edge (false by default): the first row or the domain's smallest value at the right edge of the x axis, and on the y axis the domain's smallest value at the top edge (bars grow down from it) and the first row at the bottom edge. */
export type Scale = { type: "point"; reverse?: boolean } | { type: "linear"; domain?: [number, number]; reverse?: boolean } | { type: "band"; domain?: string[]; paddingInner?: number; paddingOuter?: number; maxBandWidth?: number; bandCount?: number; groupPadding?: number; reverse?: boolean };
```

## Where it differs from shadcn/ui in the browser

- `ChartContainer` is recharts' chart too: it holds the rows, the scales, the grid (`<CartesianGrid vertical={false} />`), the x axis (`<XAxis tickLine={false} axisLine={false} tickMargin={10} />`), the tooltip (`<ChartTooltip content={<ChartTooltipContent />} />`) and the legend (`<ChartLegend content={<ChartLegendContent />} />`) as props; its children are the marks. It is a column (`flex-col`), the legend under the plot, as recharts lays its legend out inside the chart's box.
- Its descendant selectors (`[&_.recharts-cartesian-axis-tick_text]:fill-muted-foreground`, `[&_.recharts-cartesian-grid_line[stroke='#ccc']]:stroke-border/50`, `[&_.recharts-rectangle.recharts-tooltip-cursor]:fill-muted`, `[&_.recharts-curve.recharts-tooltip-cursor]:stroke-border`, `[&_.recharts-dot[stroke='#fff']]:stroke-transparent`) are the classes of those parts: the axis labels' `text-muted-foreground`, the grid's `stroke-border/50`, the cursor's `bg-muted` (a band) or `bg-border` (a line), the hover dot without a ring.
- `ChartConfig`'s CSS variables (`--color-desktop`) are the series' `color`: a theme color (`chart-1`) or a hex color (`#2563eb`), which the parts name in their classes (`bg-chart-1`, `bg-[#2563eb]`).
- recharts' margins (5 points, the x axis 30 high, the legend's height) are the plot's margins.
- A band's cursor (`fill-muted` behind the bars) is a view of the container's under the marks: `nsh_base`'s cross line is drawn over them. A point's cursor is the cross line.
- The tooltip goes beside the pointer, 10 points from it, as recharts' does.
