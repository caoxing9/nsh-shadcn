import { Button, Tooltip, TooltipContent } from "nsh-shadcn";

export function TooltipExample() {
  return (
    <Tooltip trigger={<Button label="Hover" variant="outline" />}>
      <TooltipContent text="Add to library" />
    </Tooltip>
  );
}
