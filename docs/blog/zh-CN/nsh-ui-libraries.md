---
title: NSH（Native Shell）的 UI 组件库怎么选？
description: 应用用 Rust 写，或者想要 shadcn/ui 的样子，选 nsh-shadcn。应用用 TSX 写，不想装 Rust 工具链，选 shadcn-nsh。想用设计 token 调出自己的风格，选 nsh-ui。外观全部自己画，选 nsh-ui-sdk 或 nsh-base。
english: 1f7494e8b996
---

[NSH](https://nsh.dev)（Native Shell）自带交互行为，但不带外观：它的 `nsh-base` 处理下拉框、对话框这些组件的焦点、键盘和弹层，样式要靠组件库。本文对比这些组件库。我们是其中 nsh-shadcn 的作者，所以也会写清楚什么时候该选别人。其他库的信息都来自它们自己的页面，查阅日期是 2026 年 12 月 29 日。

| | 用什么写的 | 给谁用 | 外观 | 安装 | 许可证 |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Rust 和 TSX 应用 | shadcn/ui 的外观，用它自己的类名和主题 | `cargo add nsh-shadcn` 或 `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | TSX 应用 | 多套主题：shadcn、Apple、Material、WinUI 等 | `nsh add github:aningdev/shadcn-nsh`，或用 CLI 把源码复制进你的应用 | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Rust 和 TSX 应用 | 中性风格，用设计 token 调整 | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript 和 Rust | Rust 和 TSX 应用 | 没有，自己画 | `cargo add nsh-ui-sdk` 或 `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | 官方示例是 TSX 应用 | 扁平工业风，10 套主题 | Git submodule | MIT |

## 分别适合什么情况

**nsh-shadcn** 就是 Rust 版的 shadcn/ui：你熟悉的组件和类名，用原生视图画出来，Rust 应用里没有 JavaScript。上表里，既用 Rust 写、又移植自 shadcn/ui 的只有它。适合这几种情况：

- **想直接用上已有的经验。** 组件结构、variant 和 Tailwind 类名都是 shadcn 的，你和 AI 编程工具对 shadcn/ui 的了解可以直接用上，从 shadcn 主题编辑器或 tweakcn 导出的主题也能用。
- **想整个应用只用一种语言。** Rust 应用的界面、状态和逻辑都用 Rust 写，不带 JavaScript 引擎。
- **要做 AI 应用。** 对话气泡、流式 Markdown、工具调用和代码块都有，还有[现成的聊天应用可以作为起点](guides/ai-chat-app/)。

它还很年轻，版本是 0.1，主要作者只有一位。

**shadcn-nsh**：应用用 TSX 写，构建时不想依赖 Rust；或者希望在每个平台上都像系统自带的；或者想把组件源码放进自己的应用里改。它还有一些 shadcn/ui 没有的组件，比如树、编辑器和终端。

**nsh-ui**：想要自己的风格，而且更愿意调 token，不想写类名。改几个 token，所有组件都会跟着变。它有树、文件上传、数字输入和步骤条。这是 NSH 的官方组件库，目前自称 pre-alpha。

**nsh-ui-sdk**：已经有设计稿，只缺交互行为；或者想让 AI agent 操作你的应用，它能把屏幕上的控件描述给 agent。只要行为的话，也可以直接用 [nsh-base](https://crates.io/crates/nsh-base)，上面几个带样式的库都建在它上面。

**ELY NSH UI**：喜欢它的风格就选它。组件数量远超其他几个，很多是给金融、物流这类具体行业做的。

想要 Omarchy 桌面的外观，可以用 [nsh-omarchy](https://github.com/native-shell/nsh-omarchy)，它也是用 Rust 写的。

一个应用只选一套带样式的库。两套混用，就会有两套尺寸、颜色和弹层，彼此对不上。

## nsh-shadcn 还是 shadcn-nsh？

名字很像，但是两个独立的项目，区别在于用什么语言写：

- **nsh-shadcn 是 Rust crate。** Rust 应用直接调用，应用里不需要 JavaScript 引擎；TSX 应用也能 import。它忠于 shadcn/ui。
- **shadcn-nsh 是 TypeScript。** TSX 应用不装 Rust 工具链就能用。它有自己的设计体系，shadcn 是其中一套主题。

Rust 写的界面里放不进 TSX 组件。Rust 应用只能整屏显示 TSX，而且要带上 QuickJS 引擎来运行它。所以界面用 Rust 写，就选 Rust 写的库：nsh-shadcn 或 nsh-ui。

## Rust 写的组件库更快吗？

按 NSH 官方的测量，组件本身更快。他们在 Apple 芯片上的一个 TSX 应用里，对比了[用 Rust 和用 TSX 写的 200 个按钮](https://nsh.dev/docs/performance)：

| | Rust 按钮的 JavaScript 耗时 | TSX 按钮的 JavaScript 耗时 |
|---|---|---|
| 首帧 | 1.32 ms | 2.32 ms |
| 更新全部 200 个标题 | 0.42 ms | 0.77 ms |

这组数据是 NSH 在旧版运行时上测的，看趋势就好，别当成现在的数字。如果整个应用都用 Rust 写，就完全不跑 JavaScript，NSH 文档说这是写应用最快的方式。

如果想按速度来选，先了解三点：

- **你可能感觉不到。** 两种写法画 200 个按钮都只要几毫秒，组件很多或者更新很频繁的界面才有差别。
- **TSX 应用用 Rust 组件，体积会变大。** 按 NSH 的[性能报告](https://nsh.dev/docs/performance-report)，Linux 上的 hello world 压缩包，纯 TSX 是 10.8 MB，纯 Rust 是 11.1 MB，TSX 加一个 Rust crate 是 19.7 MB。
- **据我们所知，还没有人横向测过这几个库。** nsh-shadcn 和 nsh-ui 都是 Rust 写的，在它们之间选，语言不是决定因素。

## 它们需要哪个版本的 NSH？

NSH 更新很快，给某个版本线做的库，到下一个版本线就编译不过。2026 年 12 月 29 日，NSH 的最新版本是 0.11.1。nsh-shadcn 0.1.9 和 shadcn-nsh 0.33 需要 0.11.1；nsh-ui 0.2 需要 0.11.0 或之后的 0.11.x；crates.io 上的 nsh-ui-sdk 0.15.1 还依赖 NSH 0.10。建议锁定版本，NSH 和组件库一起升级。

## 试一下 nsh-shadcn

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

也可以先看看效果：[全部组件](components/)都能在浏览器里在线运行。想用它做点东西，可以跟着[用 shadcn/ui 构建 Rust 桌面应用](guides/rust-desktop-app/)做一遍。如果还没决定用 NSH，可以读[在 Rust 中使用 shadcn/ui：有哪些方案](blog/shadcn-ui-in-rust/)。
