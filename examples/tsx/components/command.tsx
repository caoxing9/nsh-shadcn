import { signal } from "nsh";
import { Command } from "nsh-shadcn";

export function CommandExample() {
  const chosen = signal("");
  return (
    <Command
      class="max-w-md rounded-lg border border-border shadow-md"
      placeholder="Type a command or search..."
      empty="No results found."
      items={[
        { id: "calendar", label: "Calendar", icon: "calendar", group: "Suggestions" },
        { id: "emoji", label: "Search Emoji", icon: "smile", group: "Suggestions" },
        { id: "profile", label: "Profile", icon: "user", shortcut: "⌘P", group: "Settings" },
      ]}
      onSelect={(e) => chosen.set(e.id)}
    />
  );
}
