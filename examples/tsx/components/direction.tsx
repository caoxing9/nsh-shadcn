import { View } from "nsh";
import { Button, DirectionProvider } from "nsh-shadcn";

export function DirectionExample() {
  return (
    <DirectionProvider direction="rtl">
      <View class="flex-row gap-2">
        <Button label="حفظ" />
        <Button label="إلغاء" variant="outline" />
      </View>
    </DirectionProvider>
  );
}
