import { signal, Text, View } from "nsh";
import {
  ContextMenu,
  ContextMenuItem,
  ContextMenuRadioItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
} from "nsh-shadcn";

export function ContextMenuExample() {
  const chosen = signal("");
  const person = signal("pedro");
  return (
    <ContextMenu
      trigger={
        <View class="h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed border-border">
          <Text class="text-sm">Right click here</Text>
        </View>
      }
    >
      <ContextMenuItem label="Back" onSelect={() => chosen.set("Back")}>
        <ContextMenuShortcut keys="⌘[" />
      </ContextMenuItem>
      <ContextMenuItem label="Reload" onSelect={() => chosen.set("Reload")} />
      <ContextMenuSeparator />
      <ContextMenuRadioItem label="Pedro Duarte" checked={person() === "pedro"} onSelect={() => person.set("pedro")} />
      <ContextMenuRadioItem label="Colm Tuite" checked={person() === "colm"} onSelect={() => person.set("colm")} />
    </ContextMenu>
  );
}
