import { View } from "nsh";
import { Button, Toaster, toast } from "nsh-shadcn";

export function SonnerExample() {
  return (
    <View class="flex-1 flex-row items-start gap-2">
      <Button
        label="Show Toast"
        variant="outline"
        onPress={() =>
          toast("Event has been created", {
            description: "Sunday, December 03, 2023 at 9:00 AM",
            action: { label: "Undo", onClick: () => toast.info("Undone") },
          })
        }
      />
      <Button label="Error" variant="outline" onPress={() => toast.error("Event has not been created")} />
      {/* Once per app, in its root. */}
      <Toaster position="bottom-right" />
    </View>
  );
}
