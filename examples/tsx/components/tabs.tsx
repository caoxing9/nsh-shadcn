import { signal, Text } from "nsh";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "nsh-shadcn";

export function TabsExample() {
  const tab = signal("account");
  return (
    <Tabs value={tab()} onValueChange={(e) => tab.set(e.value)} class="w-[400px]">
      <TabsList>
        <TabsTrigger value="account" label="Account" />
        <TabsTrigger value="password" label="Password" />
      </TabsList>
      <TabsContent value="account">
        <Text class="text-sm">Make changes to your account here.</Text>
      </TabsContent>
      <TabsContent value="password">
        <Text class="text-sm">Change your password here.</Text>
      </TabsContent>
    </Tabs>
  );
}
