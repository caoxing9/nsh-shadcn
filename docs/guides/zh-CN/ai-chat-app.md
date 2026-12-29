---
title: 构建原生 AI 聊天应用
description: 用 shadcn/ui 的聊天组件做桌面和移动端聊天客户端：以 Markdown 流式显示回复、思考过程、工具调用、向用户提问，可接入任何兼容 OpenAI 聊天 API 的服务器。
english: 9caada6e1fc4
---

这篇指南从一个可以运行的聊天应用开始，说明该在哪里修改：它连接的模型、模型可以调用的工具，以及回复的显示方式。应用用 TSX 写，运行在 [NSH](https://nsh.dev) 上；组件是原生视图，来自一个 Rust crate。

你需要安装 [Rust](https://rustup.rs) 和 [NSH CLI](https://nsh.dev/docs/installation)。

## 启动应用

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

应用默认由一个不需要网络的演示模型来回答，所以各项功能马上就能试：流式回复、模型的思考过程、一次工具调用，以及模型向你提的一个问题。

## 接入模型

打开应用里的设置，选择一个兼容 OpenAI 聊天 API 的服务器。如果 [Ollama](https://ollama.com) 就运行在本机，地址是 `http://localhost:11434/v1`。密钥只保存在内存里，应用关闭后就没有了。想记住密钥，请存到平台专门保存机密信息的地方，不要放在应用的设置里。

模型是一个对象，它的 `reply` 会逐块产出文本、思考过程和工具调用。要接入使用其他 API 的模型，就在 `model/` 里加一个文件，实现 `model/types.ts` 中的 `Model`：

```tsx
{{ templates/chat/model/types.ts }}
```

## 给模型添加工具

`model/tools.ts` 里是模型可以调用的工具：每个工具的描述、用 JSON Schema 表示的参数，以及执行它的函数。应用自带两个工具：`current_time` 和 `ask_user`。后者不执行任何操作：应用用 [Questionnaire](components/questionnaire/) 显示它的问题，再把用户的回答交还给模型。

会修改东西（比如文件）的工具，应该先征求用户同意。模型读到的文本可能会诱导它发起调用。

## 显示回复

一条回复由多个部分组成，每个部分都有对应的组件：

| 部分 | 组件 |
|---|---|
| 文本 | [Markdown](components/markdown/)：生成过程中设置 `streaming` |
| 思考过程和工具调用 | [Trace](components/trace/)：一行，可以展开 |
| 问题 | [Questionnaire](components/questionnaire/) |
| 文本中的代码 | 在 Markdown 里显示为 [Code Block](components/code-block/) 的外观 |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

回复里的链接是模型写的，不是你写的，所以应用只打开 `http` 和 `https` 地址。

消息列表本身是 [Message Scroller](components/message-scroller/)：回复变长时它会跟着滚动，读者向上滚动时就停止跟随。

## 测试

`tests/app.test.tsx` 用演示模型运行整个应用：流式回复、Stop 按钮、回答问题、删除对话。`nsh test` 不需要网络，也不需要密钥。

## 用 Rust 写

在 Rust 里用的是同一套组件（`ui::markdown(..)`、`ui::trace()`、`ui::use_questionnaire()`）。这个应用用 TSX 写只有一个原因：在 NSH 0.11 中，Rust 的 `fetch` 只能返回完整的响应体，只有 TSX 里的才能分段返回回复。Rust 应用可以用自己的 HTTP 客户端实现流式接收。

## 下一步

- [全部组件](components/)，可在线运行
- [用 Rust 写桌面应用](guides/rust-desktop-app/)
