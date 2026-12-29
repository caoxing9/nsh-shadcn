import { serverEvents } from "./sse";
import { TOOLS } from "./tools";
import type { ChatMessage, Chunk, Model, ToolPart } from "./types";

export type Endpoint = { url: string; model: string; key: string };

type WireMessage = {
  role: "user" | "assistant" | "tool";
  content: string;
  tool_call_id?: string;
  tool_calls?: { id: string; type: "function"; function: { name: string; arguments: string } }[];
};

const callOf = ({ id, name, input }: ToolPart) => ({
  id,
  type: "function" as const,
  function: { name, arguments: input || "{}" },
});

export function wireMessages(message: ChatMessage): WireMessage[] {
  const wire: WireMessage[] = [];
  let turn: WireMessage | null = null;
  let results: WireMessage[] = [];
  const close = () => {
    if (turn) wire.push(turn, ...results);
    turn = null;
    results = [];
  };
  for (const part of message.parts) {
    if (part.type === "thinking") continue;
    if (part.type === "text" && results.length > 0) close();
    turn ??= { role: message.role, content: "" };
    if (part.type === "text") {
      turn.content += part.text;
    } else {
      turn.tool_calls = [...(turn.tool_calls ?? []), callOf(part)];
      results.push({ role: "tool", tool_call_id: part.id, content: part.output || "The user stopped this." });
    }
  }
  close();
  return wire;
}

async function refusal(response: Response): Promise<Error> {
  const body = await response.text();
  let message = body.slice(0, 300);
  try {
    message = JSON.parse(body).error?.message ?? message;
  } catch {}
  return new Error(`${response.status}: ${message || response.statusText}`);
}

export function openAiCompatible({ url, model, key }: Endpoint): Model {
  return {
    async *reply(history: ChatMessage[], signal: AbortSignal): AsyncGenerator<Chunk> {
      const response = await fetch(`${url.replace(/\/+$/, "")}/chat/completions`, {
        method: "POST",
        signal,
        headers: {
          "Content-Type": "application/json",
          ...(key ? { Authorization: `Bearer ${key}` } : {}),
        },
        body: JSON.stringify({ model, stream: true, tools: TOOLS, messages: history.flatMap(wireMessages) }),
      });
      if (!response.ok || !response.body) throw await refusal(response);

      const calls: { id: string; name: string; input: string }[] = [];
      for await (const event of serverEvents(response.body)) {
        if (event === "[DONE]") break;
        const parsed = JSON.parse(event);
        if (parsed.error) throw new Error(parsed.error.message ?? "The model stopped with an error.");
        const delta = parsed.choices?.[0]?.delta;
        const thinking = delta?.reasoning_content ?? delta?.reasoning;
        if (typeof thinking === "string" && thinking) yield { type: "thinking", text: thinking };
        if (delta?.content) yield { type: "text", text: delta.content };
        for (const piece of delta?.tool_calls ?? []) {
          const call = (calls[piece.index ?? 0] ??= { id: "", name: "", input: "" });
          call.id ||= piece.id ?? "";
          call.name += piece.function?.name ?? "";
          call.input += piece.function?.arguments ?? "";
        }
      }
      for (const [index, call] of calls.entries()) {
        if (call) yield { type: "tool", ...call, id: call.id || `call-${history.length}-${index}` };
      }
    },
  };
}
