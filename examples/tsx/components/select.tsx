import { signal } from "nsh";
import { Select } from "nsh-shadcn";

export function SelectExample() {
  const food = signal<string | null>(null);
  return (
    <Select
      class="w-[180px]"
      items={[
        { value: "apple", title: "Apple", group: "Fruits" },
        { value: "banana", title: "Banana", group: "Fruits" },
        { value: "carrot", title: "Carrot", group: "Vegetables" },
      ]}
      value={food()}
      onValueChange={(e) => food.set(e.value)}
      placeholder="Select a food"
      accessibilityLabel="Food"
    />
  );
}
