---
title: 用 shadcn/ui 构建 Rust 桌面应用
description: 从空文件夹开始，用 Rust 写一个 shadcn/ui 外观的 macOS、Windows 或 Linux 原生应用：侧边栏、页面、对话框、主题、UI 测试和打包。
english: 868b1f5480c1
---

这篇指南用 shadcn/ui 的组件和 Rust 做一个原生应用，给它加一个页面，测试这个页面，最后打包。应用里没有 web view，也没有 JavaScript：[NSH](https://nsh.dev) 用平台自己的视图来绘制组件。

你需要安装 [Rust](https://rustup.rs) 和 [NSH CLI](https://nsh.dev/docs/installation)。

## 启动应用

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

运行后会打开一个窗口，里面有侧边栏、一个卡片页面、一个任务列表，以及可以更改主题的设置。修改代码后会自动重新构建。你最常改动的是这些地方：

| 位置 | 内容 |
|---|---|
| `src/lib.rs` | 窗口、侧边栏和其中显示的页面 |
| `src/pages/` | 每个页面一个文件 |
| `src/settings.rs` | 浅色和深色、主题颜色，重启后仍然保留 |
| `tests/` | UI 测试 |

## 添加页面

这个页面用来记笔记：点击按钮打开对话框，点 Save 就把输入的内容加进去。代码写在 `src/pages/notes.rs` 里：

```rust
use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

pub fn page(notes: Signal<Vec<SharedString>>) -> View {
    let open = signal(false);
    let draft = signal(SharedString::default());
    let save = move || {
        notes.update(|notes| notes.push(draft.get_untracked()));
        draft.set(SharedString::default());
        open.set(false);
        ui::toast("Note saved").show();
    };
    view()
        .app_class("gap-4")
        .child(
            view().app_class("flex-row").child(
                ui::button("New note").icon(Some(IconName::Plus)).on_press(move || open.set(true)),
            ),
        )
        .child(each(notes, |note| note.clone(), |note, _| {
            ui::card().child(ui::card_content().child(text(move || note.get()).app_class("text-sm")))
        }))
        .child(
            ui::dialog()
                .open(move || Some(open.get()))
                .on_open_change(move |now: &bool| open.set(*now))
                .child(
                    ui::dialog_content()
                        .child(ui::dialog_header().child(ui::dialog_title("New note")))
                        .child(
                            ui::textarea()
                                .placeholder(Some("What do you want to remember?".into()))
                                .accessibility_label(Some("Note".into()))
                                .value(move || Some(draft.get()))
                                .on_change(move |value: &SharedString| draft.set(value.clone())),
                        )
                        .child(ui::dialog_footer().child(
                            ui::button("Save").disabled(move || draft.with(|d| d.trim().is_empty())).on_press(save),
                        )),
                ),
        )
}
```

如果你熟悉 shadcn/ui，这段代码应该不陌生：`DialogContent`、`DialogHeader` 和 `DialogFooter` 对应 `dialog_content()`、`dialog_header()` 和 `dialog_footer()`，prop 对应 setter，`className` 对应 `.app_class("..")`。状态放在 signal 里，读取 signal 的闭包会随它更新。

接下来把页面接入应用。在 `src/pages/mod.rs` 里：

```rust
pub mod notes;
```

在 `src/lib.rs` 里，给 `Page` 加一个变体，编译器会指出每个需要补一行的 `match`：

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

笔记和任务一样放在 `App` 里，这样用户切换页面时不会丢失：

```rust
let notes = signal(Vec::new());
```

## 测试

UI 测试像用户一样点击和输入。在 `tests/notes.test.tsx` 里：

```tsx
import { open, test } from "nsh/test";

test("a saved note shows on the page", async () => {
  const ui = await open("..", { width: 1024, height: 720 });
  await ui.press("role:button[Notes]");
  await ui.press("role:button[New note]");
  await ui.type("label:Note", "Buy milk");
  await ui.press("role:button[Save]");
  await ui.waitFor("text:Buy milk");
});
```

`nsh test` 运行测试时不打开窗口。`nsh test --target macos`（或 `windows`、`linux`）会在平台自己的视图中运行。

## 改成自己的风格

`ThemeConfig` 接受 shadcn 的基础色、强调色主题和圆角，一次改变所有组件：

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

从 shadcn 主题编辑器或 tweakcn 导出的主题可以直接使用：`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`。

单个组件用类名修改，这些类名排在组件自己的类名之后，所以优先生效：

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## 打包

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## 下一步

- [全部组件](components/)，可在线运行，附 Rust 和 TSX 代码
- [AI 聊天应用](guides/ai-chat-app/)，流式显示模型的回复
- [在 Rust 中实现 shadcn/ui 外观的其他方案](blog/shadcn-ui-in-rust/)，以及什么时候选它们
