import { signal, View } from "nsh";
import {
  Bubble,
  BubbleContent,
  Button,
  Message,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  MessageScrollerProvider,
  MessageScrollerViewport,
} from "nsh-shadcn";

type Message = { id: string; mine: boolean; text: string };

export function MessageScrollerExample() {
  const messages = signal<Message[]>([
    { id: "m0", mine: true, text: "Hi!" },
    { id: "m1", mine: false, text: "How can I help you today?" },
  ]);
  const send = () => messages.update((all) => [...all, { id: `m${all.length}`, mine: true, text: "And another." }]);
  return (
    <View class="h-[360px] w-full max-w-sm gap-2">
      <MessageScrollerProvider autoScroll>
        <MessageScroller>
          <MessageScrollerViewport accessibilityLabel="Conversation">
            <MessageScrollerContent<Message>
              each={messages()}
              keyExtractor={(message) => message.id}
              messageIds={messages().map((message) => message.id)}
              scrollAnchors={messages().filter((message) => message.mine).map((message) => message.id)}
            >
              {(message) => (
                <MessageScrollerItem>
                  <Bubble variant={message().mine ? "default" : "secondary"} align={message().mine ? "end" : "start"}>
                    <BubbleContent text={message().text} />
                  </Bubble>
                </MessageScrollerItem>
              )}
            </MessageScrollerContent>
          </MessageScrollerViewport>
          <MessageScrollerButton />
        </MessageScroller>
      </MessageScrollerProvider>
      <Button label="Send" onPress={send} />
    </View>
  );
}
