import { expect, open, test } from "nsh/test";

const SERVER = "https://model.test/v1";
const COMPLETIONS = `POST ${SERVER}/chat/completions`;
const event = (delta: object) => `data: ${JSON.stringify({ choices: [{ delta }] })}\n\n`;
const streamed = (...parts: string[]) => ({
  headers: { "content-type": "text/event-stream" },
  body: parts[0],
  parts: parts.slice(1).map((body) => ({ body, delay: 5 })),
});
const connected = { settings: JSON.stringify({ provider: "openai", url: SERVER, model: "test-model" }) };
const size = { width: 1024, height: 720 };

const ask = async (app: Awaited<ReturnType<typeof open>>, text: string) => {
  await app.type("label:Message", text);
  await app.press("label:Send");
};

test("the demo model thinks, calls a tool, asks, and writes a plan from the answers", async () => {
  const app = await open("../App.tsx", size);
  await app.press("Plan a launch");
  await app.waitFor("text:Who is it for?");
  expect(app.texts().some((text) => text.startsWith("Thought for"))).toBe(true);
  expect(app.shows("text:Ran current_time")).toBe(true);
  await app.press("text:My team");
  await app.press("label:Next");
  await app.press("text:Risks");
  await app.press("label:Answer");
  await app.waitFor("text:Launch plan");
  await app.waitUntil(() => app.shows("label:Send"));
  expect(app.shows("text:My team · Risks")).toBe(true);
  expect(app.shows("text:Write the risks")).toBe(true);
});

test("a server's reply streams in, and the request carries the conversation", async () => {
  const app = await open("../App.tsx", {
    ...size,
    storage: connected,
    network: {
      [COMPLETIONS]: streamed(
        event({ reasoning_content: "Easy." }),
        event({ content: "Hel" }),
        `${event({ content: "lo **there**" }).slice(0, 30)}`,
        `${event({ content: "lo **there**" }).slice(30)}data: [DONE]\n\n`,
      ),
    },
  });
  await ask(app, "Hi");
  await app.waitFor("text:Hello there");
  await app.waitUntil(() => app.shows("label:Send"));
  await app.type("label:Message", "Again");
  await app.submit("label:Message");
  await app.waitUntil(() => app.requests().length === 2);
  const { model, messages } = JSON.parse(`${app.requests()[1].body}`);
  expect(model).toBe("test-model");
  expect(messages).toEqual([
    { role: "user", content: "Hi" },
    { role: "assistant", content: "Hello **there**" },
    { role: "user", content: "Again" },
  ]);
});

test("a server's tool call runs, and its result goes back", async () => {
  let round = 0;
  const call = { index: 0, id: "call_1", function: { name: "current_time", arguments: "" } };
  const app = await open("../App.tsx", {
    ...size,
    storage: connected,
    network: {
      [COMPLETIONS]: () =>
        round++ === 0
          ? streamed(event({ tool_calls: [call] }), event({ tool_calls: [{ index: 0, function: { arguments: "{}" } }] }))
          : streamed(event({ content: "It is late." })),
    },
  });
  await ask(app, "What time is it?");
  await app.waitFor("text:It is late.");
  const { messages } = JSON.parse(`${app.requests()[1].body}`);
  expect(messages[1].tool_calls[0].function).toEqual({ name: "current_time", arguments: "{}" });
  expect(messages[2].role).toBe("tool");
  expect(messages[2].tool_call_id).toBe("call_1");
});

test("a refused request says why, and can be tried again", async () => {
  let round = 0;
  const app = await open("../App.tsx", {
    ...size,
    storage: connected,
    network: {
      [COMPLETIONS]: () =>
        round++ === 0 ? { status: 401, body: { error: { message: "No key" } } } : streamed(event({ content: "Welcome" })),
    },
  });
  await ask(app, "Hi");
  await app.waitFor("text:401: No key");
  await app.press("label:Try again");
  await app.waitFor("text:Welcome");
  expect(app.shows("text:401: No key")).toBe(false);
});

test("stopping a reply keeps what came, and the chat goes on", async () => {
  const app = await open("../App.tsx", {
    ...size,
    storage: connected,
    network: { [COMPLETIONS]: { ...streamed(event({ content: "Once upon a time" })), open: true } },
  });
  await ask(app, "Tell me a story");
  await app.waitUntil(() => app.texts().some((text) => text.startsWith("Once upon a time")));
  await app.press("label:Stop");
  await app.waitFor("label:Send");
  expect(app.shows("text:Once upon a time")).toBe(true);
  expect(app.shows("text:The model did not answer")).toBe(false);
});

test("conversations are kept, opened again, and deleted", async () => {
  const first = await open("../App.tsx", size);
  await first.press("What can you do?");
  await first.waitUntil(() => first.shows("label:Send") && "conversations" in first.storage());
  const app = await open("../App.tsx", { ...size, storage: first.storage() });
  await app.press("What can you do? >> nth=0");
  await app.waitFor("text:Part");
  await app.press("label:Delete What can you do?");
  await app.waitFor("text:What can I help with?");
  expect(app.shows("label:Delete What can you do?")).toBe(false);
});

test("the API key is not written to disk", async () => {
  const app = await open("../App.tsx", { ...size, storage: connected });
  await app.press("label:Settings");
  await app.type("label:API key", "secret-key");
  await app.press("label:Save");
  await app.waitUntil(() => !app.shows("label:API key"));
  expect(JSON.stringify(app.storage())).not.toContain("secret-key");
});

test("on a phone the chats are in a sheet", async () => {
  const app = await open("../App.tsx", { width: 390, height: 844 });
  expect(app.shows("label:New chat")).toBe(false);
  await app.press("label:Toggle Sidebar");
  await app.waitFor("label:New chat");
});
