import { Button, Input, Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle } from "nsh-shadcn";

export function PopoverExample() {
  return (
    <Popover align="start" trigger={<Button label="Open popover" variant="outline" />}>
      <PopoverContent class="w-80">
        <PopoverHeader>
          <PopoverTitle text="Dimensions" />
          <PopoverDescription text="Set the dimensions for the layer." />
        </PopoverHeader>
        <Input defaultValue="100%" accessibilityLabel="Width" />
      </PopoverContent>
    </Popover>
  );
}
