import { batch, computed, signal, Storage, untracked } from "nsh";
import { ASK_USER, runTool } from "./model/tools";
import type { ChatMessage, Chunk, Part, ToolPart } from "./model/types";
import { currentModel } from "./settings";

export type Conversation = { id: string; title: string; messages: ChatMessage[] };

const KEY = "conversations";
const MOST_ROUNDS = 8;

export const conversations = signal<Conversation[]>([]);
export const openId = signal<string | null>(null);
export const conversation = computed(() => conversations().find(({ id }) => id === openId()) ?? null);

const running = signal<Record<string, AbortController>>({});
export const isBusy = (id: string | null) => id !== null && id in running();

const answering = new Map<string, (answers: string) => void>();

const newId = () => crypto.randomUUID();

const save = () => Storage.setItem(KEY, JSON.stringify(untracked(conversations)));

const stopped = (part: Part): Part =>
  part.type === "tool" && (part.state === "running" || part.state === "waiting") ? { ...part, state: "stopped" } : part;

export async function loadConversations() {
  const saved = await Storage.getItem(KEY);
  if (!saved) return;
  const settled = (JSON.parse(saved) as Conversation[]).map((one) => ({
    ...one,
    messages: one.messages.map((message) => ({ ...message, parts: message.parts.map(stopped) })),
  }));
  conversations.set(settled);
}

const updateMessages = (id: string, change: (messages: ChatMessage[]) => ChatMessage[]) =>
  conversations.update((all) => all.map((one) => (one.id === id ? { ...one, messages: change(one.messages) } : one)));

const updateLast = (id: string, change: (message: ChatMessage) => ChatMessage) =>
  updateMessages(id, (messages) => messages.map((message, at) => (at === messages.length - 1 ? change(message) : message)));

const updateTool = (id: string, toolId: string, change: Partial<ToolPart>) =>
  updateLast(id, (message) => ({
    ...message,
    parts: message.parts.map((part) => (part.type === "tool" && part.id === toolId ? { ...part, ...change } : part)),
  }));

function withChunk(parts: Part[], chunk: Chunk, seconds: number): Part[] {
  const last = parts[parts.length - 1];
  const before = parts.slice(0, -1);
  if (last?.type === "thinking" && chunk.type === "thinking") return [...before, { ...last, text: last.text + chunk.text }];
  if (last?.type === "text" && chunk.type === "text") return [...before, { ...last, text: last.text + chunk.text }];
  const settled = last?.type === "thinking" ? [...before, { ...last, seconds }] : parts;
  switch (chunk.type) {
    case "text":
      return [...settled, { type: "text", text: chunk.text }];
    case "thinking":
      return [...settled, { type: "thinking", text: chunk.text, seconds: null }];
    case "tool":
      return [...settled, { ...chunk, output: "", state: chunk.name === ASK_USER ? "waiting" : "running" }];
  }
}

const answersTo = (toolId: string, signal: AbortSignal) =>
  new Promise<string>((resolve, reject) => {
    answering.set(toolId, resolve);
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  }).finally(() => answering.delete(toolId));

async function useTool(id: string, tool: { id: string; name: string }, signal: AbortSignal) {
  try {
    const output = tool.name === ASK_USER ? await answersTo(tool.id, signal) : await runTool(tool.name);
    updateTool(id, tool.id, { output, state: "done" });
  } catch (error) {
    if (signal.aborted) throw error;
    updateTool(id, tool.id, { output: `${error}`, state: "error" });
  }
}

async function takeTurn(id: string, signal: AbortSignal) {
  const model = currentModel();
  for (let round = 0; round < MOST_ROUNDS; round++) {
    const history = untracked(conversations).find((one) => one.id === id)?.messages.filter(({ parts }) => parts.length > 0);
    if (!history) return;
    const started = Date.now();
    const tools: { id: string; name: string }[] = [];
    for await (const chunk of model.reply(history, signal)) {
      const seconds = Math.max(1, Math.round((Date.now() - started) / 1000));
      updateLast(id, (message) => ({ ...message, parts: withChunk(message.parts, chunk, seconds) }));
      if (chunk.type === "tool") tools.push(chunk);
    }
    if (tools.length === 0) return;
    for (const tool of tools) await useTool(id, tool, signal);
  }
}

async function reply(id: string) {
  const controller = new AbortController();
  running.update((all) => ({ ...all, [id]: controller }));
  updateMessages(id, (messages) => [...messages, { id: newId(), role: "assistant", parts: [] }]);
  try {
    await takeTurn(id, controller.signal);
  } catch (error) {
    const message = error instanceof Error ? error.message : `${error}`;
    updateLast(id, (last) => ({
      ...last,
      parts: last.parts.map(stopped),
      error: controller.signal.aborted ? undefined : message,
    }));
  } finally {
    running.update((all) => Object.fromEntries(Object.entries(all).filter(([other]) => other !== id)));
    await save();
  }
}

export function send(text: string) {
  const message: ChatMessage = { id: newId(), role: "user", parts: [{ type: "text", text }] };
  let id = untracked(openId);
  if (id !== null && untracked(() => isBusy(id))) return;
  if (id === null) {
    id = newId();
    const started: Conversation = { id, title: text.split("\n")[0].slice(0, 60), messages: [message] };
    batch(() => {
      conversations.update((all) => [started, ...all]);
      openId.set(started.id);
    });
  } else {
    updateMessages(id, (messages) => [...messages, message]);
  }
  void reply(id);
}

export function retry(id: string) {
  updateMessages(id, (messages) => messages.slice(0, -1));
  void reply(id);
}

export const stop = (id: string) => untracked(running)[id]?.abort();

export const answer = (toolId: string, answers: Record<string, string[]>) =>
  answering.get(toolId)?.(JSON.stringify(answers));

export function remove(id: string) {
  stop(id);
  batch(() => {
    conversations.update((all) => all.filter((one) => one.id !== id));
    if (untracked(openId) === id) openId.set(null);
  });
  void save();
}
