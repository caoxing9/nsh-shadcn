import {
  Avatar,
  Bubble,
  BubbleContent,
  Message,
  MessageAvatar,
  MessageContent,
  MessageFooter,
  MessageGroup,
  MessageHeader,
} from "nsh-shadcn";

export function MessageExample() {
  return (
    <MessageGroup>
      <Message align="end">
        <MessageContent>
          <Bubble align="end">
            <BubbleContent text="Can you check the build?" />
          </Bubble>
          <MessageFooter text="Read" />
        </MessageContent>
      </Message>
      <Message>
        <MessageAvatar>
          <Avatar fallback="AI" />
        </MessageAvatar>
        <MessageContent>
          <MessageHeader text="Assistant" />
          <Bubble variant="secondary">
            <BubbleContent text="It passed." />
          </Bubble>
        </MessageContent>
      </Message>
    </MessageGroup>
  );
}
