import { signal } from "nsh";
import { ToggleGroup, ToggleGroupItem } from "nsh-shadcn";

export function ToggleGroupExample() {
  const marks = signal(["bold"]);
  return (
    <ToggleGroup type="multiple" variant="outline" value={marks()} onValueChange={(e) => marks.set(e.value)}>
      <ToggleGroupItem value="bold" icon="bold" accessibilityLabel="Bold" />
      <ToggleGroupItem value="italic" icon="italic" accessibilityLabel="Italic" />
      <ToggleGroupItem value="underline" icon="underline" accessibilityLabel="Underline" />
    </ToggleGroup>
  );
}
