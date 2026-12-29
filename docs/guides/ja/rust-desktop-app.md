---
title: shadcn/ui で作る Rust デスクトップアプリ
description: 空のフォルダーから始めて、shadcn/ui の見た目を持つ macOS、Windows、Linux 向けのネイティブアプリを Rust で作ります。サイドバー、ページ、ダイアログ、テーマ、UI テスト、パッケージ化まで扱います。
english: 868b1f5480c1
---

このガイドでは、shadcn/ui のコンポーネントを使って Rust でネイティブアプリを作り、ページの追加、そのテスト、アプリのパッケージ化までを行います。アプリには WebView も JavaScript も含まれません。[NSH](https://nsh.dev) が、プラットフォーム自身のビューでコンポーネントを描画します。

[Rust](https://rustup.rs) と [NSH CLI](https://nsh.dev/docs/installation) が必要です。

## アプリを作成する

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

ウィンドウが開き、サイドバー、カードを並べたページ、タスクの一覧、テーマを変更できる設定が表示されます。コードを編集すると、自動で再ビルドされます。よく編集するのは次の場所です。

| 場所 | 内容 |
|---|---|
| `src/lib.rs` | ウィンドウ、サイドバー、表示するページ |
| `src/pages/` | ページごとに 1 ファイル |
| `src/settings.rs` | ライトとダーク、テーマの色。次回の起動時にも引き継がれます |
| `tests/` | UI テスト |

## ページを追加する

メモを保存するページを作ります。ボタンを押すとダイアログが開き、Save を押すと入力した内容が追加されます。`src/pages/notes.rs` に次のように書きます。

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

shadcn/ui を知っていれば、見覚えのある構成です。`DialogContent`、`DialogHeader`、`DialogFooter` は、それぞれ `dialog_content()`、`dialog_header()`、`dialog_footer()` になります。prop はセッターに、`className` は `.app_class("..")` になります。状態はシグナルに保持し、シグナルを読むクロージャーはその変化に追従します。

次に、このページをアプリに登録します。`src/pages/mod.rs` に追加します。

```rust
pub mod notes;
```

`src/lib.rs` では、`Page` にバリアントを追加します。対応する行が必要な `match` は、コンパイラーがすべて教えてくれます。

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

メモはタスクと同じく `App` に置くので、ページを切り替えても消えません。

```rust
let notes = signal(Vec::new());
```

## テストする

UI テストでは、ユーザーと同じようにボタンを押したり文字を入力したりします。`tests/notes.test.tsx` に書きます。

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

`nsh test` は、ウィンドウを開かずにテストを実行します。`nsh test --target macos`（または `windows`、`linux`）を使うと、プラットフォーム自身のビューで実行します。

## 見た目を変える

`ThemeConfig` では、shadcn のベースカラー、アクセントテーマ、角丸を指定でき、すべてのコンポーネントの見た目が一度に変わります。

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

shadcn のテーマエディターや tweakcn からエクスポートしたテーマは、そのまま使えます: `nsh_shadcn::theme::apply_css(include_str!("theme.css"))`。

コンポーネントを 1 つだけ変えるときは、クラスを指定します。指定したクラスはコンポーネント自身のクラスより後に置かれるため、優先されます。

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## パッケージ化する

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## 次のステップ

- [すべてのコンポーネント](components/): 実際に動かしながら、Rust と TSX のコードを確認できます
- [AI チャットアプリ](guides/ai-chat-app/): モデルの応答をストリーミング表示します
- [shadcn/ui の見た目を Rust で実現するほかの方法](blog/shadcn-ui-in-rust/)と、それぞれを選ぶ場面
