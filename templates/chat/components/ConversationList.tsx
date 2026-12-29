import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuButton,
  SidebarMenuItem,
} from "nsh-shadcn";
import { conversations, openId, remove } from "../conversations";

export function ConversationList() {
  return (
    <Sidebar>
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton label="New chat" icon="square-pen" onPress={() => openId.set(null)} />
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel label="Chats" />
          <SidebarGroupContent>
            <SidebarMenu>
              <Each of={conversations()} key={(one) => one.id}>
                {(one) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton
                      label={one().title}
                      isActive={openId() === one().id}
                      onPress={() => openId.set(one().id)}
                    />
                    <SidebarMenuAction
                      icon="trash-2"
                      showOnHover
                      accessibilityLabel={`Delete ${one().title}`}
                      onPress={() => remove(one().id)}
                    />
                  </SidebarMenuItem>
                )}
              </Each>
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
    </Sidebar>
  );
}
