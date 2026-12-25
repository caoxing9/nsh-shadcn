import { signal } from "nsh";
import { Button, Calendar, Popover, PopoverContent } from "nsh-shadcn";

export function DatePickerExample() {
  const open = signal(false);
  const date = signal<string | null>(null);
  return (
    <Popover
      open={open()}
      onOpenChange={(e) => open.set(e.open)}
      align="start"
      trigger={<Button label={date() ?? "Pick a date"} icon="calendar" variant="outline" class="w-[240px] justify-start" />}
    >
      <PopoverContent class="w-auto p-0">
        <Calendar
          selected={date()}
          onSelect={(e) => {
            date.set(typeof e.selected === "string" ? e.selected : null);
            open.set(false);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
