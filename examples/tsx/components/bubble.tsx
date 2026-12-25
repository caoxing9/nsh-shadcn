import { Text } from "nsh";
import { Bubble, BubbleContent, BubbleGroup, BubbleReactions } from "nsh-shadcn";

export function BubbleExample() {
  return (
    <BubbleGroup>
      <Bubble variant="secondary">
        <BubbleContent text="Hey, are you around?" />
        <BubbleReactions accessibilityLabel="1 reaction">
          <Text class="text-xs">👍</Text>
        </BubbleReactions>
      </Bubble>
      <Bubble align="end">
        <BubbleContent text="Yes, just a minute." />
      </Bubble>
    </BubbleGroup>
  );
}
