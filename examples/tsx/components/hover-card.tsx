import { Text } from "nsh";
import { Button, HoverCard, HoverCardContent } from "nsh-shadcn";

export function HoverCardExample() {
  return (
    <HoverCard openDelay={300} trigger={<Button label="@nextjs" variant="link" />}>
      <HoverCardContent class="w-80">
        <Text class="text-sm font-semibold">@nextjs</Text>
        <Text class="text-sm">The React Framework, created and maintained by @vercel.</Text>
      </HoverCardContent>
    </HoverCard>
  );
}
