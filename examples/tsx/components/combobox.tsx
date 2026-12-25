import { signal } from "nsh";
import { Combobox } from "nsh-shadcn";

export function ComboboxExample() {
  const framework = signal<string | null>(null);
  return (
    <Combobox
      class="w-[240px]"
      items={[
        { value: "next.js", title: "Next.js" },
        { value: "remix", title: "Remix" },
        { value: "astro", title: "Astro" },
      ]}
      value={framework()}
      onValueChange={(e) => framework.set(e.value)}
      placeholder="Select a framework"
      empty="No framework found."
      accessibilityLabel="Framework"
    />
  );
}
