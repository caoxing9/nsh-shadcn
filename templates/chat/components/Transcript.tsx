import { View } from "nsh";
import {
  Bubble,
  BubbleContent,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  MessageScrollerProvider,
  MessageScrollerViewport,
} from "nsh-shadcn";
import { type Conversation, isBusy } from "../conversations";
import type { ChatMessage } from "../model/types";
import { Reply } from "./Reply";

const textOf = (message: ChatMessage) => message.parts.map((part) => (part.type === "text" ? part.text : "")).join("");

export function Transcript(props: { conversation: Conversation }) {
  const messages = () => props.conversation.messages;
  const isLast = (message: ChatMessage) => message.id === messages()[messages().length - 1]?.id;
  return (
    <MessageScrollerProvider autoScroll class="flex-1">
      <MessageScroller>
        <MessageScrollerViewport accessibilityLabel="Conversation">
          <MessageScrollerContent<ChatMessage>
            padding={16}
            each={messages()}
            keyExtractor={(message) => message.id}
            messageIds={messages().map((message) => message.id)}
            scrollAnchors={messages()
              .filter((message) => message.role === "user")
              .map((message) => message.id)}
          >
            {(message) => (
              <MessageScrollerItem>
                <View class="w-full max-w-3xl self-center px-4">
                  <If
                    when={message().role === "user"}
                    else={
                      <Reply
                        conversation={props.conversation.id}
                        message={message()}
                        busy={isBusy(props.conversation.id)}
                        last={isLast(message())}
                      />
                    }
                  >
                    <Bubble variant="secondary" align="end">
                      <BubbleContent text={textOf(message())} />
                    </Bubble>
                  </If>
                </View>
              </MessageScrollerItem>
            )}
          </MessageScrollerContent>
        </MessageScrollerViewport>
        <MessageScrollerButton />
      </MessageScroller>
    </MessageScrollerProvider>
  );
}
