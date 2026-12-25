import { signal } from "nsh";
import {
  Button,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Input,
} from "nsh-shadcn";

export function DialogExample() {
  // Leave `open` out when nothing but the trigger and the close buttons moves it.
  const open = signal(false);
  return (
    <Dialog
      open={open()}
      onOpenChange={(e) => open.set(e.open)}
      trigger={<Button label="Edit profile" variant="outline" />}
    >
      <DialogContent class="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle text="Edit profile" />
          <DialogDescription text="Click save when you're done." />
        </DialogHeader>
        <Input defaultValue="Pedro Duarte" accessibilityLabel="Name" />
        <DialogFooter>
          <DialogClose button={<Button label="Cancel" variant="outline" />} />
          <Button label="Save changes" onPress={() => open.set(false)} />
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
