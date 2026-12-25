import { signal, View } from "nsh";
import { Label, RadioGroup, RadioGroupItem } from "nsh-shadcn";

export function RadioGroupExample() {
  const density = signal("default");
  return (
    <RadioGroup value={density()} onValueChange={(e) => density.set(e.value)} accessibilityLabel="Density">
      <View class="flex-row items-center gap-3">
        <RadioGroupItem value="default" accessibilityLabel="Default" />
        <Label text="Default" />
      </View>
      <View class="flex-row items-center gap-3">
        <RadioGroupItem value="compact" accessibilityLabel="Compact" />
        <Label text="Compact" />
      </View>
    </RadioGroup>
  );
}
