// A settings screen built from nsh-shadcn's components in TSX: tabs, a card
// with a form (fields, inputs, a select, switches), a dialog, a dropdown
// menu, toasts and a light / dark switch.
import { colorScheme, mount, Scroll, setColorScheme, signal, Text, View } from "nsh";
import {
  Avatar,
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  Input,
  Select,
  Separator,
  Switch,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  Toaster,
  toast,
} from "nsh-shadcn";

const languages = [
  { value: "en", title: "English" },
  { value: "fr", title: "Français" },
  { value: "de", title: "Deutsch" },
  { value: "ja", title: "日本語" },
];

function Header() {
  const dark = () => colorScheme() === "dark";
  return (
    <View class="flex-row items-center gap-3 border-b border-border px-6 py-3">
      <View class="flex-1 flex-row items-center gap-2">
        <Text class="text-lg font-semibold text-foreground">Acme</Text>
        <Badge label="Beta" variant="secondary" />
      </View>
      <Button
        label={dark() ? "Light mode" : "Dark mode"}
        variant="outline"
        size="sm"
        onPress={() => setColorScheme(dark() ? "light" : "dark")}
      />
      <DropdownMenu
        align="end"
        contentClass="w-56"
        trigger={
          <DropdownMenuTrigger label="Ada Lovelace" variant="ghost" size="sm">
            <Avatar fallback="AL" size="sm" />
          </DropdownMenuTrigger>
        }
      >
        <DropdownMenuLabel label="My Account" />
        <DropdownMenuSeparator />
        <DropdownMenuItem label="Profile" icon="user">
          <DropdownMenuShortcut keys="⇧⌘P" />
        </DropdownMenuItem>
        <DropdownMenuItem label="Billing" icon="credit-card" />
        <DropdownMenuItem label="Settings" icon="settings">
          <DropdownMenuShortcut keys="⌘," />
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem
          label="Log out"
          icon="log-out"
          variant="destructive"
          onSelect={() => toast("Signed out", { description: "See you soon." })}
        />
      </DropdownMenu>
    </View>
  );
}

function AccountTab() {
  const name = signal("Ada Lovelace");
  const email = signal("ada@example.com");
  const language = signal<string | null>("en");
  const emailInvalid = () => !/^[^@\s]+@[^@\s]+$/.test(email());

  const save = () => {
    if (emailInvalid()) {
      toast.error("Check the highlighted fields");
      return;
    }
    toast.success("Settings saved", { description: `${name()} · ${email()}` });
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle title="Profile" />
        <CardDescription description="How others see you across the workspace." />
      </CardHeader>
      <CardContent>
        <FieldGroup>
          <Field>
            <FieldLabel label="Name" />
            <Input value={name()} onChange={(e) => name.set(e.value)} accessibilityLabel="Name" />
          </Field>
          <Field invalid={emailInvalid()}>
            <FieldLabel label="Email" />
            <Input
              type="email"
              value={email()}
              invalid={emailInvalid()}
              onChange={(e) => email.set(e.value)}
              accessibilityLabel="Email"
            />
            {/* Mounted only while invalid: an empty FieldError still takes a gap of the Field. */}
            <If when={emailInvalid()}>
              <FieldError errors={["Enter a valid email address."]} />
            </If>
          </Field>
          <Field>
            <FieldLabel label="Language" />
            <Select
              items={languages}
              value={language()}
              onValueChange={(e) => language.set(e.value)}
              placeholder="Choose a language"
              accessibilityLabel="Language"
            />
            <FieldDescription label="The language of the interface and of emails." />
          </Field>
        </FieldGroup>
      </CardContent>
      <CardFooter class="justify-end gap-2">
        <Button label="Save changes" onPress={save} />
      </CardFooter>
    </Card>
  );
}

function NotificationsTab() {
  const product = signal(true);
  const security = signal(true);
  const marketing = signal(false);
  const row = (title: string, description: string, on: () => boolean, set: (v: boolean) => void) => (
    <Field orientation="horizontal">
      <FieldContent>
        <FieldLabel label={title} />
        <FieldDescription label={description} />
      </FieldContent>
      <Switch checked={on()} onCheckedChange={(e) => set(e.checked)} accessibilityLabel={title} />
    </Field>
  );
  return (
    <Card>
      <CardHeader>
        <CardTitle title="Notifications" />
        <CardDescription description="Choose what we email you about." />
      </CardHeader>
      <CardContent>
        <FieldGroup>
          {row("Product updates", "New features and improvements.", product, (v) => product.set(v))}
          <Separator />
          {row("Security alerts", "Sign-ins from new devices.", security, (v) => security.set(v))}
          <Separator />
          {row("Marketing", "Offers, events and newsletters.", marketing, (v) => marketing.set(v))}
        </FieldGroup>
      </CardContent>
    </Card>
  );
}

function TeamTab() {
  const open = signal(false);
  const invitee = signal("");
  const invite = () => {
    const who = invitee().trim();
    open.set(false);
    invitee.set("");
    toast("Invitation sent", {
      description: who === "" ? "We emailed your teammate." : `We emailed ${who}.`,
      action: { label: "Undo", onClick: () => toast.info("Invitation withdrawn") },
    });
  };
  return (
    <Card>
      <CardHeader>
        <CardTitle title="Team" />
        <CardDescription description="Invite people to collaborate on your projects." />
      </CardHeader>
      <CardContent>
        <Text class="text-sm text-muted-foreground">You are the only member of this workspace.</Text>
      </CardContent>
      <CardFooter>
        <Dialog
          open={open()}
          onOpenChange={(e) => open.set(e.open)}
          trigger={<Button label="Invite teammate" variant="outline" icon="plus" />}
        >
          <DialogContent class="sm:max-w-[425px]">
            <DialogHeader>
              <DialogTitle text="Invite a teammate" />
              <DialogDescription text="They get an email with a link to join this workspace." />
            </DialogHeader>
            <Field>
              <FieldLabel label="Email" />
              <Input
                type="email"
                placeholder="grace@example.com"
                value={invitee()}
                onChange={(e) => invitee.set(e.value)}
                onSubmit={invite}
                accessibilityLabel="Teammate's email"
              />
            </Field>
            <DialogFooter>
              <DialogClose button={<Button label="Cancel" variant="outline" />} />
              <Button label="Send invite" onPress={invite} />
            </DialogFooter>
          </DialogContent>
        </Dialog>
      </CardFooter>
    </Card>
  );
}

function App() {
  return (
    // shadcn's globals.css gives the body `bg-background text-foreground`: text the components
    // leave uncolored (an outline or ghost button's label) inherits the foreground from here.
    <View class="flex-1 bg-background text-foreground">
      <Header />
      <Scroll class="flex-1" contentClass="items-center px-6 py-6">
        <View class="w-full max-w-[560px] gap-4">
          <View class="gap-1">
            <Text class="text-2xl font-semibold tracking-tight text-foreground">Settings</Text>
            <Text class="text-sm text-muted-foreground">Manage your account and preferences.</Text>
          </View>
          <Tabs defaultValue="account">
            <TabsList>
              <TabsTrigger value="account" label="Account" />
              <TabsTrigger value="notifications" label="Notifications" />
              <TabsTrigger value="team" label="Team" />
            </TabsList>
            <TabsContent value="account">
              <AccountTab />
            </TabsContent>
            <TabsContent value="notifications">
              <NotificationsTab />
            </TabsContent>
            <TabsContent value="team">
              <TeamTab />
            </TabsContent>
          </Tabs>
        </View>
      </Scroll>
      <Toaster position="bottom-right" />
    </View>
  );
}

mount(App);
