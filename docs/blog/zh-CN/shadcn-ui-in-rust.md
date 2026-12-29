---
title: 在 Rust 中使用 shadcn/ui：有哪些方案
description: 怎样让 Rust 应用拥有 shadcn/ui 的外观：nsh-shadcn、GPUI Kit、Dioxus components，或者在 Tauri 里用原版。它们各自用什么绘制、在哪些平台运行、什么时候选。
english: f12c0c0cd40c
---

shadcn/ui 是给浏览器用的 React 组件。想让 Rust 应用拥有它的外观，主要有四条路。我们是其中 nsh-shadcn 的作者，所以也会写清楚什么时候该选别人。其他方案的信息都来自它们自己的页面，查阅时间是 2026 年 12 月。

| | 用什么绘制 | 运行平台 | 你写什么 | 与 shadcn/ui 的关系 |
|---|---|---|---|---|
| **nsh-shadcn**，基于 [NSH](https://github.com/longbridge/nsh) | 原生视图：AppKit、UIKit、Android、Win32、GTK 4；Web 上是 HTML | macOS、Windows、Linux、iOS、Android、Web | Rust 或 TSX | 移植版：沿用 shadcn 自己的类名、组件结构、props 和主题 |
| [GPUI Kit](https://github.com/longbridge/gpui-component)（gpui-component） | GPUI，在 GPU 上绘制 | macOS、Windows、Linux、WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | web view；WGPU 或 Freya 为实验性支持 | Web、macOS、Windows、Linux、iOS、Android | Rust（`rsx!`） | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) 加 shadcn/ui 原版 | 系统的 web view | Windows、macOS、Linux、iOS、Android | UI 用 TypeScript，背后用 Rust | 原版 |

## 分别适合什么情况

**nsh-shadcn**：想要原生视图加 shadcn 的外观，桌面和手机都要支持；或者团队（或团队用的 AI 编程工具）熟悉 shadcn/ui，因为类名和组件结构都一样。它还很年轻，版本是 0.1，NSH 也一样，版本之间会有变动。

**GPUI Kit**：适合绘制量大的桌面应用，比如编辑器或交易界面。GPUI 自己绘制每个像素，所以应用在各个平台上看起来都一样，也不使用平台的控件。

**Dioxus**：应用主要是网站；或者想在 Rust 里用 React 的模型，底层是 HTML 和 CSS。

**Tauri**：已经有用 shadcn/ui 的 React 应用，或者需要某个没有 Rust 替代品的 Web 库。你用到的是真正的 shadcn/ui，同时也带上了 web view。

## 不需要 shadcn 的外观

[egui](https://github.com/emilk/egui)、[iced](https://github.com/iced-rs/iced) 和 [Slint](https://github.com/slint-ui/slint) 都是成熟的 Rust GUI 库，各有自己的外观。如果不是非要 shadcn/ui，可以从中选一个：egui 适合工具和调试面板，iced 适合 Elm 风格的应用，Slint 用自己的标记语言写 UI，也能用在嵌入式设备上。

Leptos 和 Yew 曾经有一个 [shadcn/ui 移植版](https://github.com/RustForWeb/shadcn-ui)，仓库已在 2026 年 2 月归档。

## nsh-shadcn 有多接近原版？

每个组件都和浏览器里 shadcn 自己的标记并排绘制，在浅色和深色下逐一对比。CSS 能做到而 NSH 做不到的地方，组件页面会在“NSH 的不同之处”里列出。目前没有的是 `form`，它是对 react-hook-form 的封装。

## 试一下

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

也可以先看看效果：[全部组件](components/)都能在浏览器里在线运行。想用它做点东西，可以跟着[用 shadcn/ui 构建 Rust 桌面应用](guides/rust-desktop-app/)做一遍。
