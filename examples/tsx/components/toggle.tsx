import { signal, View } from "nsh";
import { Toggle } from "nsh-shadcn";

export function ToggleExample() {
  const bold = signal(false);
  return (
    <View class="flex-row gap-2">
      <Toggle icon="bold" pressed={bold()} onPressedChange={(e) => bold.set(e.pressed)} accessibilityLabel="Bold" />
      <Toggle icon="bookmark" label="Bookmark" variant="outline" size="sm" />
    </View>
  );
}
