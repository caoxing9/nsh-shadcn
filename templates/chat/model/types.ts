export type TextPart = { type: "text"; text: string };

export type ThinkingPart = { type: "thinking"; text: string; seconds: number | null };

export type ToolState = "running" | "waiting" | "done" | "error" | "stopped";

export type ToolPart = {
  type: "tool";
  id: string;
  name: string;
  input: string;
  output: string;
  state: ToolState;
};

export type Part = TextPart | ThinkingPart | ToolPart;

export type ChatMessage = {
  id: string;
  role: "user" | "assistant";
  parts: Part[];
  error?: string;
};

export type Chunk =
  | { type: "text"; text: string }
  | { type: "thinking"; text: string }
  | { type: "tool"; id: string; name: string; input: string };

export interface Model {
  reply(history: ChatMessage[], signal: AbortSignal): AsyncIterable<Chunk>;
}
