import { Text, View } from "nsh";
import { Button } from "nsh-shadcn";
import { send } from "../conversations";

const SUGGESTIONS = ["Plan a launch", "What can you do?"];

export function Welcome() {
  return (
    <View class="flex-1 items-center justify-center gap-6 p-6">
      <Text class="text-center text-2xl font-semibold">What can I help with?</Text>
      <View class="flex-row flex-wrap justify-center gap-2">
        <Each of={SUGGESTIONS}>
          {(suggestion) => (
            <Button label={suggestion()} variant="outline" size="sm" onPress={() => send(suggestion())} />
          )}
        </Each>
      </View>
    </View>
  );
}
