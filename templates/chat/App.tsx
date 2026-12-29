import { mount, Text, View } from "nsh";
import { Separator, SidebarInset, SidebarProvider, SidebarTrigger } from "nsh-shadcn";
import { Composer } from "./components/Composer";
import { ConversationList } from "./components/ConversationList";
import { ModelSettings } from "./components/ModelSettings";
import { Transcript } from "./components/Transcript";
import { Welcome } from "./components/Welcome";
import { conversation, loadConversations } from "./conversations";
import { loadSettings } from "./settings";

function Header() {
  return (
    <View class="h-14 shrink-0 flex-row items-center gap-2 border-b border-border px-4">
      <SidebarTrigger />
      <Separator orientation="vertical" class="mr-2 h-4" />
      <Text class="flex-1 truncate text-sm font-medium">{conversation()?.title ?? "New chat"}</Text>
      <ModelSettings />
    </View>
  );
}

function App() {
  void loadSettings();
  void loadConversations();
  return (
    <View class="flex-1 bg-background pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] text-base text-foreground">
      <SidebarProvider>
        <ConversationList />
        <SidebarInset>
          <Header />
          <If when={conversation()} else={<Welcome />}>
            {(open) => <Transcript conversation={open()} />}
          </If>
          <View class="w-full max-w-3xl self-center p-4 pt-2">
            <Composer />
          </View>
        </SidebarInset>
      </SidebarProvider>
    </View>
  );
}

mount(App);
