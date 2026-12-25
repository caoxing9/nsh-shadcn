import { signal, Text, View } from "nsh";
import { InputOtp } from "nsh-shadcn";

export function InputOtpExample() {
  const code = signal("");
  return (
    <View class="gap-2">
      <InputOtp maxLength={6} groups={2} value={code()} onChange={(e) => code.set(e.value)} accessibilityLabel="Code" />
      <Text class="text-sm text-muted-foreground">{code() === "" ? "Enter your one-time password." : `You entered: ${code()}`}</Text>
    </View>
  );
}
