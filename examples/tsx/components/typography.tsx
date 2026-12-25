import { Text, View } from "nsh";

export function TypographyExample() {
  return (
    <View class="gap-4">
      <Text class="text-4xl font-extrabold tracking-tight text-balance">Taxing Laughter</Text>
      <Text class="text-2xl font-semibold tracking-tight">The Joke Tax</Text>
      <Text class="leading-7">The king repealed the joke tax.</Text>
      <Text class="border-l-2 border-border pl-6 italic">"After all, everyone enjoys a good joke."</Text>
      <Text class="text-sm text-muted-foreground">Enter your email address.</Text>
    </View>
  );
}
