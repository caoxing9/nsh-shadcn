import { View } from "nsh";
import { Avatar, AvatarGroup, AvatarGroupCount } from "nsh-shadcn";

export function AvatarExample() {
  return (
    <View class="flex-row items-center gap-6">
      <Avatar src="https://github.com/shadcn.png" alt="@shadcn" fallback="CN" />
      <Avatar fallback="ER" size="lg" />
      <AvatarGroup accessibilityLabel="Members">
        <Avatar fallback="CN" />
        <Avatar fallback="LR" />
        <AvatarGroupCount count="+3" />
      </AvatarGroup>
    </View>
  );
}
