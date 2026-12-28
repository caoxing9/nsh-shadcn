import { signal } from "nsh";
import {
  Button,
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  Input,
  Switch,
  validate,
} from "nsh-shadcn";

export function FieldExample() {
  const password = signal("");
  const checked = signal(false);
  const errors = () =>
    checked()
      ? validate(password(), {
          required: "Choose a password.",
          minLength: { length: 8, message: "Use at least 8 characters." },
        })
      : [];
  return (
    <FieldGroup>
      <Field invalid={errors().length > 0}>
        <FieldLabel label="Password" />
        <Input
          type="password"
          value={password()}
          invalid={errors().length > 0}
          onChange={(e) => password.set(e.value)}
          accessibilityLabel="Password"
        />
        <FieldDescription label="Must be at least 8 characters long." />
        <If when={errors().length > 0}>
          <FieldError errors={errors()} />
        </If>
      </Field>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel label="Multi-factor authentication" />
          <FieldDescription label="Asks for a code when you sign in." />
        </FieldContent>
        <Switch defaultChecked accessibilityLabel="Multi-factor authentication" />
      </Field>
      <Button label="Save" class="self-start" onPress={() => checked.set(true)} />
    </FieldGroup>
  );
}
