import { signal, Text, View } from "nsh";
import {
  NavigationMenu,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  navigationMenuTriggerStyle,
} from "nsh-shadcn";

export function NavigationMenuExample() {
  const page = signal("");
  return (
    <NavigationMenu>
      <NavigationMenuList>
        <NavigationMenuItem label="Components">
          <View class="w-[300px] gap-1">
            <NavigationMenuLink onSelect={() => page.set("alert-dialog")}>
              <Text class="text-sm font-medium">Alert Dialog</Text>
              <Text class="text-sm text-muted-foreground">Interrupts the user and expects a response.</Text>
            </NavigationMenuLink>
          </View>
        </NavigationMenuItem>
        <NavigationMenuLink class={navigationMenuTriggerStyle()} onSelect={() => page.set("docs")}>
          <Text>Docs</Text>
        </NavigationMenuLink>
      </NavigationMenuList>
    </NavigationMenu>
  );
}
