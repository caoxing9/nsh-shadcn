import { openUrl, View } from "nsh";
import {
  Alert,
  AlertDescription,
  AlertTitle,
  Button,
  Markdown,
  Trace,
  TraceCollapsible,
  TraceCollapsibleContent,
  TraceCollapsibleTrigger,
  TraceIcon,
  TraceLine,
  TraceTitle,
} from "nsh-shadcn";
import { retry } from "../conversations";
import { ASK_USER } from "../model/tools";
import type { ChatMessage, Part, TextPart, ThinkingPart, ToolPart } from "../model/types";
import { AskedQuestions } from "./AskedQuestions";

function Thinking(props: { part: ThinkingPart; busy: boolean }) {
  const running = () => props.busy && props.part.seconds === null;
  const title = () => (props.part.seconds === null ? (running() ? "Thinking" : "Thought") : `Thought for ${props.part.seconds}s`);
  return (
    <Trace>
      <TraceCollapsible>
        <TraceCollapsibleTrigger>
          <TraceLine status={running() ? "running" : undefined}>
            <TraceIcon icon="sparkles" />
            <TraceTitle text={title()} />
          </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent text={props.part.text} />
      </TraceCollapsible>
    </Trace>
  );
}

const TOOL_TITLES: Record<ToolPart["state"], string> = {
  running: "Running",
  waiting: "Running",
  done: "Ran",
  error: "Failed to run",
  stopped: "Stopped",
};

function ToolCall(props: { part: ToolPart }) {
  const status = () => (props.part.state === "running" ? "running" : props.part.state === "error" ? "error" : undefined);
  return (
    <Trace>
      <TraceCollapsible>
        <TraceCollapsibleTrigger>
          <TraceLine status={status()}>
            <TraceIcon icon="terminal" />
            <TraceTitle text={`${TOOL_TITLES[props.part.state]} ${props.part.name}`} />
          </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent text={props.part.output || props.part.input} />
      </TraceCollapsible>
    </Trace>
  );
}

const isWebAddress = (url: string) => /^https?:\/\//i.test(url);

function Written(props: { part: TextPart; streaming: boolean }) {
  const open = (url: string) => {
    if (isWebAddress(url)) void openUrl(url);
  };
  return <Markdown text={props.part.text} streaming={props.streaming} size="sm" onLinkPress={(e) => open(e.url)} />;
}

function ReplyPart(props: { part: Part; busy: boolean; last: boolean }) {
  return (
    <>
      <If when={props.part.type === "thinking" && props.part}>
        {(part) => <Thinking part={part() as ThinkingPart} busy={props.busy && props.last} />}
      </If>
      <If when={props.part.type === "text" && props.part}>
        {(part) => <Written part={part() as TextPart} streaming={props.busy && props.last} />}
      </If>
      <If when={props.part.type === "tool" && props.part.name !== ASK_USER && props.part}>
        {(part) => <ToolCall part={part() as ToolPart} />}
      </If>
      <If when={props.part.type === "tool" && props.part.name === ASK_USER && props.part}>
        {(part) => <AskedQuestions part={part() as ToolPart} />}
      </If>
    </>
  );
}

function Waiting() {
  return (
    <Trace>
      <TraceLine status="running">
        <TraceIcon icon="loader-circle" />
        <TraceTitle text="Waiting for the model" />
      </TraceLine>
    </Trace>
  );
}

export function Reply(props: { conversation: string; message: ChatMessage; busy: boolean; last: boolean }) {
  const running = () => props.busy && props.last;
  return (
    <View class="w-full gap-3">
      <Each of={props.message.parts} key="index">
        {(part, index) => (
          <ReplyPart part={part()} busy={running()} last={index() === props.message.parts.length - 1} />
        )}
      </Each>
      <If when={running() && props.message.parts.length === 0}>
        <Waiting />
      </If>
      <If when={props.message.error}>
        {(error) => (
          <View class="gap-2">
            <Alert variant="destructive" icon="circle-alert">
              <AlertTitle title="The model did not answer" />
              <AlertDescription description={error()} />
            </Alert>
            <If when={props.last && !props.busy}>
              <View class="flex-row">
                <Button label="Try again" variant="outline" size="sm" icon="rotate-ccw" onPress={() => retry(props.conversation)} />
              </View>
            </If>
          </View>
        )}
      </If>
    </View>
  );
}
