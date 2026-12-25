import { Button, ButtonGroup } from "nsh-shadcn";

export function ButtonGroupExample() {
  return (
    <ButtonGroup accessibilityLabel="Message actions">
      <Button label="Archive" variant="outline" />
      <Button label="Report" variant="outline" />
      <Button icon="ellipsis" size="icon" variant="outline" accessibilityLabel="More" />
    </ButtonGroup>
  );
}
