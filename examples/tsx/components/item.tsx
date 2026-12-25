import { Button, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from "nsh-shadcn";

export function ItemExample() {
  return (
    <ItemGroup class="gap-4">
      <Item variant="outline">
        <ItemMedia variant="icon" icon="badge-check" />
        <ItemContent>
          <ItemTitle title="Your profile has been verified." />
          <ItemDescription description="It shows on your public page." />
        </ItemContent>
        <ItemActions>
          <Button label="Open" size="sm" variant="outline" />
        </ItemActions>
      </Item>
    </ItemGroup>
  );
}
