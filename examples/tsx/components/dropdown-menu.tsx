import { signal } from "nsh";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuTrigger,
} from "nsh-shadcn";

export function DropdownMenuExample() {
  const chosen = signal("");
  const statusBar = signal(true);
  return (
    <DropdownMenu align="start" trigger={<DropdownMenuTrigger label="Open" variant="outline" />}>
      <DropdownMenuLabel label="My Account" />
      <DropdownMenuItem label="Profile" icon="user" onSelect={() => chosen.set("Profile")}>
        <DropdownMenuShortcut keys="⇧⌘P" />
      </DropdownMenuItem>
      <DropdownMenuSub label="Invite users">
        <DropdownMenuItem label="Email" onSelect={() => chosen.set("Email")} />
      </DropdownMenuSub>
      <DropdownMenuCheckboxItem
        label="Status Bar"
        checked={statusBar()}
        onCheckedChange={(e) => statusBar.set(e.checked)}
      />
      <DropdownMenuSeparator />
      <DropdownMenuItem label="Delete" variant="destructive" onSelect={() => chosen.set("Delete")} />
    </DropdownMenu>
  );
}
