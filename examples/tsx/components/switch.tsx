import { signal, View } from "nsh";
import { Label, Switch } from "nsh-shadcn";

export function SwitchExample() {
  const airplane = signal(false);
  return (
    <View class="flex-row items-center gap-2">
      <Switch checked={airplane()} onCheckedChange={(e) => airplane.set(e.checked)} accessibilityLabel="Airplane mode" />
      <Label text="Airplane Mode" />
    </View>
  );
}
