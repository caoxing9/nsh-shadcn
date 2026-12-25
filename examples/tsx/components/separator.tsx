import { Text, View } from "nsh";
import { Separator } from "nsh-shadcn";

export function SeparatorExample() {
  return (
    <View class="gap-4">
      <Text class="text-sm">Above</Text>
      <Separator />
      <View class="h-5 flex-row items-center gap-4">
        <Text class="text-sm">Blog</Text>
        <Separator orientation="vertical" />
        <Text class="text-sm">Docs</Text>
      </View>
    </View>
  );
}
