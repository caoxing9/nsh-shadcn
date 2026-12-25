import { signal, View } from "nsh";
import { Checkbox, Label } from "nsh-shadcn";

export function LabelExample() {
  const accepted = signal(false);
  return (
    <View class="flex-row items-center gap-2">
      <Checkbox checked={accepted()} onCheckedChange={(e) => accepted.set(e.checked)} accessibilityLabel="Accept terms" />
      <Label text="Accept terms and conditions" onPress={() => accepted.update((on) => !on)} />
    </View>
  );
}
