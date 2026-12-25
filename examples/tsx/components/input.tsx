import { signal } from "nsh";
import { Input } from "nsh-shadcn";

export function InputExample() {
  const email = signal("");
  return (
    <Input
      type="email"
      placeholder="Email"
      value={email()}
      onChange={(e) => email.set(e.value)}
      accessibilityLabel="Email"
    />
  );
}
