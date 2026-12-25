import { Text } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh-shadcn";

export function ResizableExample() {
  return (
    <ResizablePanelGroup orientation="horizontal" withHandle class="h-[200px] w-full rounded-lg border border-border">
      <ResizablePanel defaultSize={25} minSize={15}>
        <Text class="p-6 font-semibold">Sidebar</Text>
      </ResizablePanel>
      <ResizablePanel defaultSize={75}>
        <Text class="p-6 font-semibold">Content</Text>
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}
