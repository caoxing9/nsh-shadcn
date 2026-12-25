import { View } from "nsh";
import { Spinner } from "nsh-shadcn";

export function SpinnerExample() {
  return (
    <View class="flex-row items-center gap-4">
      <Spinner />
      <Spinner class="size-8 text-blue-500" accessibilityLabel="Loading results" />
    </View>
  );
}
