import {
  Button,
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
} from "nsh-shadcn";

export function SheetExample() {
  return (
    <Sheet trigger={<Button label="Open" variant="outline" />}>
      <SheetContent side="right">
        <SheetHeader>
          <SheetTitle text="Edit profile" />
          <SheetDescription text="Make changes to your profile here." />
        </SheetHeader>
        <SheetFooter>
          <SheetClose button={<Button label="Close" variant="outline" />} />
        </SheetFooter>
      </SheetContent>
    </Sheet>
  );
}
