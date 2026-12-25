import { signal } from "nsh";
import { Calendar, type CalendarValue } from "nsh-shadcn";

export function CalendarExample() {
  // ISO dates; with `mode="range"`, `[start, end]`.
  const date = signal<CalendarValue>("2026-10-28");
  return (
    <Calendar
      mode="single"
      selected={date()}
      onSelect={(e) => date.set(e.selected)}
      captionLayout="dropdown"
      class="rounded-md border border-border shadow-sm"
    />
  );
}
