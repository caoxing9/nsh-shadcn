import { ASK_USER } from "./tools";
import type { ChatMessage, Chunk, Model, ToolPart } from "./types";

const QUESTIONS = {
  questions: [
    {
      name: "audience",
      title: "Who is it for?",
      description: "This decides how much the plan explains.",
      required: true,
      choices: [
        { value: "team", label: "My team", description: "They know the project." },
        { value: "customers", label: "Customers", description: "They have not seen it yet." },
      ],
    },
    {
      name: "include",
      title: "What should the plan include?",
      multiple: true,
      choices: [
        { value: "timeline", label: "A timeline" },
        { value: "risks", label: "Risks" },
        { value: "budget", label: "A budget" },
      ],
    },
  ],
};

const THOUGHT = "A plan reads differently for a team and for customers, so I need to know who it is for before I write it.";

const ABOUT = `This is a **demo model**: it runs in the app, without a network, so you can see every part of a conversation.

Open *Settings* to talk to a real one. Any server with OpenAI's chat API works, for example [Ollama](https://ollama.com) on this machine:

\`\`\`sh
ollama run qwen3
\`\`\`

| Part | Component |
| :-- | :-- |
| This text | \`Markdown\` |
| Thoughts and tool calls | \`Trace\` |
| Questions to you | \`Questionnaire\` |

Try **"Plan a launch"** to see it think, call a tool and ask you something.`;

const answersOf = (tool: ToolPart): Record<string, string[]> => {
  try {
    return JSON.parse(tool.output);
  } catch {
    return {};
  }
};

const plan = (tool: ToolPart) => {
  const { audience = [], include = [] } = answersOf(tool);
  const sections = include.map((name) => `- [ ] Write the **${name}**`).join("\n");
  return `## Launch plan

For **${audience.join(", ") || "everyone"}**, in three steps:

1. Agree on what ships
2. Try it with five people
3. Announce it

${sections || "- [ ] Nothing more to add"}

> Ask me to change any step.`;
};

const pause = (ms: number, signal: AbortSignal) =>
  new Promise<void>((resolve, reject) => {
    const stop = () => {
      clearTimeout(timer);
      reject(signal.reason);
    };
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", stop);
      resolve();
    }, ms);
    if (signal.aborted) stop();
    else signal.addEventListener("abort", stop, { once: true });
  });

async function* spoken(type: "text" | "thinking", text: string, signal: AbortSignal): AsyncGenerator<Chunk> {
  for (const word of text.match(/\S+\s*|\s+/g) ?? []) {
    await pause(15, signal);
    yield { type, text: word };
  }
}

export const demoModel: Model = {
  async *reply(history: ChatMessage[], signal: AbortSignal): AsyncGenerator<Chunk> {
    const last = history[history.length - 1];
    const lastPart = last.parts[last.parts.length - 1];
    if (lastPart?.type === "tool") {
      if (lastPart.name === ASK_USER) {
        yield* spoken("text", plan(lastPart), signal);
      } else {
        yield { type: "tool", id: `${last.id}-ask`, name: ASK_USER, input: JSON.stringify(QUESTIONS) };
      }
      return;
    }
    const request = last.parts.map((part) => (part.type === "text" ? part.text : "")).join("");
    if (/plan/i.test(request)) {
      yield* spoken("thinking", THOUGHT, signal);
      yield { type: "tool", id: `${last.id}-time`, name: "current_time", input: "{}" };
    } else {
      yield* spoken("text", ABOUT, signal);
    }
  },
};
