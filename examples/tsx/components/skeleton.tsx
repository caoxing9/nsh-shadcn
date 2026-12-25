import { View } from "nsh";
import { Skeleton } from "nsh-shadcn";

export function SkeletonExample() {
  return (
    <View class="flex-row items-center gap-4">
      <Skeleton class="size-12 rounded-full" />
      <View class="gap-2">
        <Skeleton class="h-4 w-[250px]" />
        <Skeleton class="h-4 w-[200px]" />
      </View>
    </View>
  );
}
