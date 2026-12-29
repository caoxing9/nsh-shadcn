import { signal } from "nsh";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Field,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  Input,
  Select,
} from "nsh-shadcn";
import { apiKey, saveSettings, type Settings, settings } from "../settings";

const PROVIDERS = [
  { value: "demo", title: "Demo, in the app" },
  { value: "openai", title: "A server with OpenAI's chat API" },
];

export function ModelSettings() {
  const open = signal(false);
  const draft = signal<Settings>(settings());
  const key = signal("");
  const change = (part: Partial<Settings>) => draft.update((now) => ({ ...now, ...part }));
  const show = (visible: boolean) => {
    if (visible) {
      draft.set(settings());
      key.set(apiKey());
    }
    open.set(visible);
  };
  const save = async () => {
    await saveSettings(draft(), key());
    open.set(false);
  };
  return (
    <Dialog
      open={open()}
      onOpenChange={(e) => show(e.open)}
      trigger={<Button variant="ghost" size="icon-sm" icon="settings" accessibilityLabel="Settings" />}
    >
      <DialogContent class="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle text="Model" />
          <DialogDescription text="Which model answers you." />
        </DialogHeader>
        <FieldGroup>
          <Field>
            <FieldLabel label="Provider" />
            <Select
              accessibilityLabel="Provider"
              items={PROVIDERS}
              value={draft().provider}
              onValueChange={(e) => change({ provider: e.value === "openai" ? "openai" : "demo" })}
            />
          </Field>
          <If when={draft().provider === "openai"}>
            <Field>
              <FieldLabel label="Address" />
              <Input
                type="url"
                accessibilityLabel="Address"
                value={draft().url}
                onChange={(e) => change({ url: e.value })}
              />
            </Field>
            <Field>
              <FieldLabel label="Model" />
              <Input accessibilityLabel="Model" value={draft().model} onChange={(e) => change({ model: e.value })} />
            </Field>
            <Field>
              <FieldLabel label="API key" />
              <Input
                type="password"
                accessibilityLabel="API key"
                value={key()}
                onChange={(e) => key.set(e.value)}
              />
              <FieldDescription label="Kept until the app closes, never written to disk. A local server needs none." />
            </Field>
          </If>
        </FieldGroup>
        <DialogFooter>
          <Button label="Save" onPress={save} />
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
