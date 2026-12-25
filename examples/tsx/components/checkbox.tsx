import { signal, View } from "nsh";
import { Checkbox, Label } from "nsh-shadcn";

export function CheckboxExample() {
  const on = signal(true);
  return (
    <View class="flex-row items-center gap-3">
      <Checkbox checked={on()} onCheckedChange={(e) => on.set(e.checked)} accessibilityLabel="Notifications" />
      <Label text="Enable notifications" onPress={() => on.update((v) => !v)} />
    </View>
  );
}
