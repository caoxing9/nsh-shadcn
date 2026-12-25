import { View } from "nsh";
import { Kbd, KbdGroup } from "nsh-shadcn";

export function KbdExample() {
  return (
    <View class="flex-row items-center gap-4">
      <KbdGroup>
        <Kbd key="Ctrl" />
        <Kbd key="B" />
      </KbdGroup>
      <Kbd icon="command" accessibilityLabel="Command" />
    </View>
  );
}
