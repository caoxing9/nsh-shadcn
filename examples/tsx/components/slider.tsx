import { signal, Text, View } from "nsh";
import { Slider } from "nsh-shadcn";

export function SliderExample() {
  const volume = signal([50]);
  return (
    <View class="w-[60%] gap-4">
      <Slider value={volume()} max={100} step={1} onValueChange={(e) => volume.set(e.value)} accessibilityLabel="Volume" />
      <Text class="text-sm text-muted-foreground">{`${volume()[0]}%`}</Text>
    </View>
  );
}
