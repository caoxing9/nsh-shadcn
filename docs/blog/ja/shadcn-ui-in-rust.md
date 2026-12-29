---
title: Rust で shadcn/ui を使う: 選択肢の比較
description: Rust アプリを shadcn/ui の見た目にする方法として、nsh-shadcn、GPUI Kit、Dioxus components、Tauri 上の本家 shadcn/ui を比較します。それぞれの描画方法、動作環境、選ぶべき場面を説明します。
english: f12c0c0cd40c
---

shadcn/ui は、ブラウザー向けの React コンポーネントです。Rust アプリを同じ見た目にするには、主に 4 つの方法があります。筆者はその 1 つである nsh-shadcn の作者なので、ほかの方法のほうが合う場合はそう書いています。ほかのプロジェクトに関する記述は、2026 年 12 月に確認した各プロジェクトのページに基づきます。

| | 描画方法 | 動作環境 | 書く言語 | shadcn/ui との関係 |
|---|---|---|---|---|
| [NSH](https://github.com/longbridge/nsh) 上の **nsh-shadcn** | ネイティブビュー: AppKit、UIKit、Android、Win32、GTK 4。Web では HTML | macOS、Windows、Linux、iOS、Android、Web | Rust または TSX | 移植。クラス、パーツ、props、テーマは shadcn のもの |
| [GPUI Kit](https://github.com/longbridge/gpui-component)（gpui-component） | GPUI（GPU で描画） | macOS、Windows、Linux、WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | WebView。WGPU と Freya は実験的 | Web、macOS、Windows、Linux、iOS、Android | Rust（`rsx!`） | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) と shadcn/ui 本体 | システムの WebView | Windows、macOS、Linux、iOS、Android | UI は TypeScript、その裏側は Rust | 本家 |

## どれをいつ選ぶか

**nsh-shadcn** は、デスクトップでもスマートフォンでも、ネイティブビューと shadcn の見た目を両立させたい場合に向いています。チームやコーディングエージェントが shadcn/ui を知っている場合にも適しています。クラス文字列とパーツが同じだからです。まだ新しく、バージョンは 0.1 です。NSH も同様に新しいため、バージョン間で変更があるものと考えてください。

**GPUI Kit** は、エディターやトレーディング画面のように描画量の多いデスクトップアプリに向いています。GPUI はすべてのピクセルを自分で描画するため、アプリはどの環境でも同じ見た目になり、プラットフォームのコントロールは使いません。

**Dioxus** は、アプリの大部分が Web サイトの場合や、HTML と CSS を土台に React のモデルを Rust で使いたい場合に向いています。

**Tauri** は、shadcn/ui を使った React アプリがすでにある場合や、Rust に相当するものがない Web ライブラリが必要な場合に向いています。本物の shadcn/ui を使えますが、WebView も付いてきます。

## shadcn の見た目が不要な場合

[egui](https://github.com/emilk/egui)、[iced](https://github.com/iced-rs/iced)、[Slint](https://github.com/slint-ui/slint) は、独自の見た目を持つ、実績のある Rust の GUI ライブラリです。shadcn/ui が必須でなければ、この中から選んでください。egui はツールやデバッグパネルに、iced は Elm スタイルのアプリに、Slint は独自のマークアップ言語で書く UI に向いており、Slint は組み込み機器でも使えます。

Leptos と Yew 向けには [shadcn/ui の移植](https://github.com/RustForWeb/shadcn-ui)がありましたが、リポジトリは 2026 年 2 月にアーカイブされました。

## nsh-shadcn はどこまで近いか

各コンポーネントを、ブラウザーで描画した shadcn 自身のマークアップと並べ、ライトとダークの両方で比較しています。CSS でできることが NSH でできない場合は、コンポーネントのページの「NSH での違い」に記載しています。含まれていないのは `form` で、これは react-hook-form のラッパーです。

## 試してみる

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

先に見てみたい場合は、[すべてのコンポーネント](components/)をブラウザーで実際に動かせます。何か作ってみるなら、[shadcn/ui で作る Rust デスクトップアプリ](guides/rust-desktop-app/)に沿って進めてください。
