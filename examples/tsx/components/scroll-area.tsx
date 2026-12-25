import { Text, View } from "nsh";
import { ScrollArea } from "nsh-shadcn";

const tags = Array.from({ length: 50 }, (_, i) => `v1.2.0-beta.${50 - i}`);

export function ScrollAreaExample() {
  return (
    <ScrollArea class="h-72 w-48 rounded-md border border-border">
      <View class="p-4">
        <Each of={tags}>{(tag) => <Text class="py-2 text-sm">{tag()}</Text>}</Each>
      </View>
    </ScrollArea>
  );
}
