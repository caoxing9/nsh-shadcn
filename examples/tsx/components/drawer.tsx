import {
  Button,
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
} from "nsh-shadcn";

export function DrawerExample() {
  return (
    <Drawer trigger={<Button label="Open Drawer" variant="outline" />}>
      <DrawerContent direction="bottom">
        <DrawerHeader>
          <DrawerTitle text="Move Goal" />
          <DrawerDescription text="Set your daily activity goal." />
        </DrawerHeader>
        <DrawerFooter>
          <DrawerClose button={<Button label="Cancel" variant="outline" />} />
        </DrawerFooter>
      </DrawerContent>
    </Drawer>
  );
}
