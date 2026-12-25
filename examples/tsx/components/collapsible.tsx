import { signal, Text, View } from "nsh";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "nsh-shadcn";

export function CollapsibleExample() {
  const open = signal(true);
  return (
    <Collapsible open={open()} onOpenChange={(e) => open.set(e.open)} class="w-[350px] gap-2">
      <View class="flex-row items-center justify-between px-4">
        <Text class="text-sm font-semibold">Starred repositories</Text>
        <CollapsibleTrigger icon="chevrons-up-down" variant="ghost" size="icon" accessibilityLabel="Toggle" />
      </View>
      <CollapsibleContent>
        <Text class="rounded-md border border-border px-4 py-2 font-mono text-sm">@radix-ui/colors</Text>
      </CollapsibleContent>
    </Collapsible>
  );
}
