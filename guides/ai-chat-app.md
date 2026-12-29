# Build a native AI chat app

A desktop and mobile chat client on shadcn/ui's chat components: replies streamed as Markdown, thoughts, tool calls, questions to the user, any server with OpenAI's chat API.

This guide starts from a chat app that works and shows where to change it: the model it talks to, the tools the model
may call, and how a reply is drawn. The app is TSX on [NSH](https://nsh.dev); its components are native views from a
Rust crate.

You need [Rust](https://rustup.rs) and the [NSH CLI](https://nsh.dev/docs/installation).

## Start the app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

It answers from a demo model that needs no network, so everything can be tried at once: a reply that streams, the
model's thoughts, a tool call, and a question it asks you.

## Connect a model

Open the settings in the app and choose a server with OpenAI's chat API. For [Ollama](https://ollama.com) on the same
machine the address is `http://localhost:11434/v1`. The key is kept in memory only: it is gone when the app closes. To
remember it, store it where your platform keeps secrets, not in the app's settings.

A model is an object whose `reply` yields chunks of text, thoughts and tool calls. One with another API is a file in
`model/` that keeps to `Model`, from `model/types.ts`:

```tsx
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
```

## Give the model a tool

`model/tools.ts` holds what the model may call: each tool's description, its parameters as a JSON Schema, and the
function that runs it. The app has two, `current_time` and `ask_user`. The second does not run anything: the app draws
its questions with [Questionnaire](https://caoxing9.github.io/nsh-shadcn/components/questionnaire.md) and gives the user's answers back to the model.

A tool that changes something, such as a file, should ask the user first. A model can be talked into a call by the text
it reads.

## Draw the reply

A reply is a list of parts, and each has its component:

| Part | Component |
|---|---|
| Text | [Markdown](https://caoxing9.github.io/nsh-shadcn/components/markdown.md): `streaming` while it is written |
| Thoughts and tool calls | [Trace](https://caoxing9.github.io/nsh-shadcn/components/trace.md): one line that opens |
| A question | [Questionnaire](https://caoxing9.github.io/nsh-shadcn/components/questionnaire.md) |
| Code in the text | [Code Block](https://caoxing9.github.io/nsh-shadcn/components/code-block.md)'s look, inside Markdown |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

A link in a reply is the model's text, not yours: the app opens only `http` and `https` addresses.

The list itself is a [Message Scroller](https://caoxing9.github.io/nsh-shadcn/components/message-scroller.md): it follows the reply as it grows, and stops
following when the reader scrolls up.

## Test it

`tests/app.test.tsx` runs the whole app on the demo model: a reply that streams, Stop, a question answered, a
conversation deleted. `nsh test` needs no network and no key.

## In Rust

The components are the same from Rust (`ui::markdown(..)`, `ui::trace()`, `ui::use_questionnaire()`). The app is TSX for
one reason: in NSH 0.11, `fetch` in Rust gives the whole body, and only in TSX does it give a reply piece by piece. A
Rust app can stream with an HTTP client of its own.

## Next

- [Every component](https://caoxing9.github.io/nsh-shadcn/components/), running live
- [A desktop app in Rust](https://caoxing9.github.io/nsh-shadcn/guides/rust-desktop-app.md)
