import { signal, Text, View } from "nsh";
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from "nsh-shadcn";
import { isBusy, openId, send, stop } from "../conversations";
import { settings } from "../settings";

export function Composer() {
  const draft = signal("");
  const busy = () => isBusy(openId());
  const submit = () => {
    const text = draft().trim();
    if (!text || busy()) return;
    draft.set("");
    send(text);
  };
  const model = () => (settings().provider === "demo" ? "Demo model" : settings().model);
  return (
    <InputGroup class="w-full bg-background">
      <InputGroupTextarea
        accessibilityLabel="Message"
        placeholder="Ask anything"
        submitOnReturn
        value={draft()}
        onChange={(e) => draft.set(e.value)}
        onSubmit={submit}
      />
      <InputGroupAddon align="block-end">
        <Text class="text-xs text-muted-foreground">{model()}</Text>
        <View class="flex-1" />
        <If
          when={busy()}
          else={
            <InputGroupButton
              icon="arrow-up"
              size="icon-sm"
              variant="default"
              accessibilityLabel="Send"
              disabled={!draft().trim()}
              onPress={submit}
            />
          }
        >
          <InputGroupButton
            icon="square"
            size="icon-sm"
            variant="secondary"
            accessibilityLabel="Stop"
            onPress={() => stop(openId()!)}
          />
        </If>
      </InputGroupAddon>
    </InputGroup>
  );
}
