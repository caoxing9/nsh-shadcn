import { signal } from "nsh";
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "nsh-shadcn";

export function InputGroupExample() {
  const query = signal("");
  return (
    <InputGroup>
      {/* The parts show in the order they are given: a start addon goes first. */}
      <InputGroupAddon icon="search" />
      <InputGroupInput
        placeholder="Search..."
        value={query()}
        onChange={(e) => query.set(e.value)}
        accessibilityLabel="Search"
      />
      <InputGroupAddon align="inline-end">
        <InputGroupButton label="Clear" onPress={() => query.set("")} />
      </InputGroupAddon>
    </InputGroup>
  );
}
