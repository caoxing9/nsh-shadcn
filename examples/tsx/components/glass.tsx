import { cleanup, signal, Text, View } from "nsh";
import {
  Button,
  Card,
  CardDescription,
  CardHeader,
  CardTitle,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  setMenuColor,
} from "nsh-shadcn";

export function GlassExample() {
  const translucent = signal(false);
  const fill = (on: boolean) => {
    translucent.set(on);
    setMenuColor(on ? "translucent" : "default");
  };
  cleanup(() => setMenuColor("default"));
  return (
    <View class="gap-4 rounded-xl bg-linear-to-br from-cyan-300 via-violet-600 to-orange-400 p-6">
      <View class="flex-row gap-2">
        <Button
          label={translucent() ? "Solid menus" : "Translucent menus"}
          variant="secondary"
          onPress={() => fill(!translucent())}
        />
        <DropdownMenu align="start" trigger={<DropdownMenuTrigger label="File" variant="secondary" />}>
          <DropdownMenuItem label="New window" />
          <DropdownMenuItem label="Share" />
          <DropdownMenuSeparator />
          <DropdownMenuItem label="Print" />
        </DropdownMenu>
        <DropdownMenu
          align="start"
          popupClass="rounded-2xl border-transparent bg-popover/40 backdrop-blur-2xl glass"
          trigger={<DropdownMenuTrigger label="Liquid Glass" variant="secondary" />}
        >
          <DropdownMenuItem label="Copy" />
          <DropdownMenuItem label="Paste" />
        </DropdownMenu>
      </View>
      <Text class="text-5xl leading-normal font-bold text-white">Native glass</Text>
      <Card class="w-80 bg-card/70 backdrop-blur-2xl">
        <CardHeader>
          <CardTitle title="Now playing" />
          <CardDescription description="Weightless, Marconi Union" />
        </CardHeader>
      </Card>
    </View>
  );
}
