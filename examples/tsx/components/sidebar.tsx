import { signal, Text, View } from "nsh";
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from "nsh-shadcn";

const pages = [
  { title: "Home", icon: "house" },
  { title: "Inbox", icon: "inbox" },
  { title: "Settings", icon: "settings" },
] as const;

export function SidebarExample() {
  const page = signal("Home");
  return (
    <SidebarProvider>
      <Sidebar collapsible="icon">
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel label="Application" />
            <SidebarGroupContent>
              <SidebarMenu>
                <Each of={pages}>
                  {(item) => (
                    <SidebarMenuItem>
                      <SidebarMenuButton
                        label={item().title}
                        icon={item().icon}
                        tooltip={item().title}
                        isActive={page() === item().title}
                        onPress={() => page.set(item().title)}
                      />
                    </SidebarMenuItem>
                  )}
                </Each>
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <SidebarInset>
        <View class="h-16 flex-row items-center gap-2 px-4">
          <SidebarTrigger />
          <Text class="text-sm">{page()}</Text>
        </View>
      </SidebarInset>
    </SidebarProvider>
  );
}
