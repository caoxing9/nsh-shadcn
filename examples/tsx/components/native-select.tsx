import { signal } from "nsh";
import { NativeSelect } from "nsh-shadcn";

export function NativeSelectExample() {
  const status = signal("todo");
  return (
    <NativeSelect
      options={[
        { value: "todo", title: "Todo" },
        { value: "in-progress", title: "In Progress" },
        { value: "done", title: "Done" },
      ]}
      value={status()}
      onChange={(e) => status.set(e.value)}
      accessibilityLabel="Status"
    />
  );
}
