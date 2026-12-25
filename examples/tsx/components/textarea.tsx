import { signal } from "nsh";
import { Textarea } from "nsh-shadcn";

export function TextareaExample() {
  const message = signal("");
  return (
    <Textarea
      placeholder="Type your message here."
      value={message()}
      onChange={(e) => message.set(e.value)}
      accessibilityLabel="Message"
    />
  );
}
