import { signal } from "nsh";
import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, Input, Switch } from "nsh-shadcn";

export function FieldExample() {
  const password = signal("");
  const short = () => password() !== "" && password().length < 8;
  return (
    <FieldGroup>
      <Field invalid={short()}>
        <FieldLabel label="Password" />
        <Input
          type="password"
          value={password()}
          invalid={short()}
          onChange={(e) => password.set(e.value)}
          accessibilityLabel="Password"
        />
        <FieldDescription label="Must be at least 8 characters long." />
        <If when={short()}>
          <FieldError errors={["The password is too short."]} />
        </If>
      </Field>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel label="Multi-factor authentication" />
          <FieldDescription label="Asks for a code when you sign in." />
        </FieldContent>
        <Switch defaultChecked accessibilityLabel="Multi-factor authentication" />
      </Field>
    </FieldGroup>
  );
}
