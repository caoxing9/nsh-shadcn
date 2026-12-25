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
