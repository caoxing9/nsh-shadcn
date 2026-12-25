import { Text, View } from "nsh";
import { AspectRatio } from "nsh-shadcn";

export function AspectRatioExample() {
  return (
    <View class="w-[320px]">
      <AspectRatio ratio={16 / 9} class="rounded-lg bg-muted">
        <Text class="p-4 text-sm text-muted-foreground">16 : 9</Text>
      </AspectRatio>
    </View>
  );
}
