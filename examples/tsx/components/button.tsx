import { signal, Text, View } from "nsh";
import { Button } from "nsh-shadcn";

export function ButtonExample() {
  const saves = signal(0);
  return (
    <View class="flex-row flex-wrap items-center gap-2">
      <Button label="Save" onPress={() => saves.update((n) => n + 1)} />
      <Button label="New branch" variant="outline" size="sm" icon="git-branch" />
      <Button label="Delete" variant="destructive" />
      <Button icon="plus" size="icon" variant="outline" accessibilityLabel="Add" />
      <Button label="Please wait" icon="loader-circle" disabled />
      <Text class="text-sm text-muted-foreground">{`Saved ${saves()} times`}</Text>
    </View>
  );
}
