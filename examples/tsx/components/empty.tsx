import { Button, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "nsh-shadcn";

export function EmptyExample() {
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon" icon="folder-code" />
        <EmptyTitle title="No Projects Yet" />
        <EmptyDescription description="Get started by creating your first project." />
      </EmptyHeader>
      <EmptyContent>
        <Button label="Create Project" />
      </EmptyContent>
    </Empty>
  );
}
