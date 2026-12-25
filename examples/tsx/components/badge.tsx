import { View } from "nsh";
import { Badge } from "nsh-shadcn";

export function BadgeExample() {
  return (
    <View class="flex-row flex-wrap gap-2">
      <Badge label="Badge" />
      <Badge label="Secondary" variant="secondary" />
      <Badge label="Destructive" variant="destructive" />
      <Badge label="Verified" variant="outline" icon="badge-check" />
    </View>
  );
}
