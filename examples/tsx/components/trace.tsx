import {
  Trace,
  TraceCollapsible,
  TraceCollapsibleContent,
  TraceCollapsibleTrigger,
  TraceDescription,
  TraceIcon,
  TraceLine,
  TraceTitle,
} from "nsh-shadcn";

export function TraceExample() {
  return (
    <Trace>
      <TraceCollapsible>
        <TraceCollapsibleTrigger>
          <TraceLine>
            <TraceIcon icon="terminal" />
            <TraceTitle text="Ran node --version" />
            <TraceDescription text="0.2s" />
          </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent text="v24.18.0" />
      </TraceCollapsible>
      <TraceLine status="running">
        <TraceIcon icon="loader-circle" />
        <TraceTitle text="Running pnpm build" />
      </TraceLine>
    </Trace>
  );
}
