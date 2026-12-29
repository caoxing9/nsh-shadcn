# My App

A native AI chat app in TSX, with [shadcn/ui's components](https://caoxing9.github.io/nsh-shadcn/) on
[NSH](https://nsh.dev). Made from nsh-shadcn's chat template.

```sh
nsh run                    # a window on this machine, rebuilt as you edit
nsh run --target ios       # or android, web, linux, windows, macos
nsh check                  # types
nsh test                   # tests/app.test.tsx, headless
nsh package --target macos # an app to give to others
```

It needs the [NSH CLI](https://nsh.dev/docs/installation) and [Rust](https://rustup.rs), which builds the components.

It starts with a demo model that runs in the app. Settings takes any server with OpenAI's chat API: its address, a
model's name and a key. For a model on this machine, `ollama run qwen3` and keep the address as it is. The key is kept in
memory only, so it is asked for again at the next start; do not ship an app with a key of yours in it.

| Where | What |
|---|---|
| `App.tsx` | The window: the list of chats, the open one, the composer |
| `components/` | A file per part of the screen |
| `conversations.ts` | The chats, and an agent's turn: the model replies, tools run, the model goes on |
| `model/types.ts` | What a model gives: text, thoughts, tool calls |
| `model/openai.ts` | A model behind OpenAI's chat API |
| `model/demo.ts` | The demo model |
| `model/tools.ts` | The tools the model can call: add yours to `TOOLS` and `runTool` |
| `nsh.json` | The app's name, id, version |

A tool that changes something should ask the user first: `ask_user` in `model/tools.ts` shows how a call can wait for an
answer.
