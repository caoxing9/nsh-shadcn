import { signal, View } from "nsh";
import { Checkbox, Label } from "nsh-shadcn";

export function CheckboxExample() {
  const email = signal(true);
  const push = signal(false);
  const all = () => email() && push();
  const setAll = (on: boolean) => {
    email.set(on);
    push.set(on);
  };
  return (
    <View class="gap-3">
      <View class="flex-row items-center gap-3">
        <Checkbox
          checked={all()}
          indeterminate={email() !== push()}
          onCheckedChange={(e) => setAll(e.checked)}
          accessibilityLabel="All notifications"
        />
        <Label text="All notifications" onPress={() => setAll(!all())} />
      </View>
      <View class="flex-row items-center gap-3 pl-7">
        <Checkbox checked={email()} onCheckedChange={(e) => email.set(e.checked)} accessibilityLabel="Email" />
        <Label text="Email" onPress={() => email.update((v) => !v)} />
      </View>
      <View class="flex-row items-center gap-3 pl-7">
        <Checkbox checked={push()} onCheckedChange={(e) => push.set(e.checked)} accessibilityLabel="Push" />
        <Label text="Push" onPress={() => push.update((v) => !v)} />
      </View>
    </View>
  );
}
