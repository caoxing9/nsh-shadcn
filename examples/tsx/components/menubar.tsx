import { signal } from "nsh";
import { Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut } from "nsh-shadcn";

export function MenubarExample() {
  const chosen = signal("");
  const urls = signal(true);
  return (
    <Menubar>
      <MenubarMenu label="File">
        <MenubarItem label="New Tab" onSelect={() => chosen.set("New Tab")}>
          <MenubarShortcut keys="⌘T" />
        </MenubarItem>
        <MenubarSeparator />
        <MenubarItem label="Print..." onSelect={() => chosen.set("Print")} />
      </MenubarMenu>
      <MenubarMenu label="View">
        <MenubarCheckboxItem label="Always Show Full URLs" checked={urls()} onCheckedChange={(e) => urls.set(e.checked)} />
      </MenubarMenu>
    </Menubar>
  );
}
