---
title: NSH（Native Shell）ではどの UI ライブラリを使うべきか
description: Rust で書くアプリや、shadcn/ui の見た目にしたいアプリには nsh-shadcn。Rust ツールチェーンを使わない TSX アプリには shadcn-nsh。デザイントークンで独自の見た目を作るなら nsh-ui。すべて自分で描画するなら nsh-ui-sdk か nsh-base を選びます。
english: 1f7494e8b996
---

[NSH](https://nsh.dev)（Native Shell）は動作を提供しますが、見た目は提供しません。`nsh-base` がセレクトやダイアログのフォーカス、キーボード操作、ポップアップを受け持ち、スタイルはライブラリに任せています。このページでは、そうしたライブラリを比較します。筆者はその 1 つである nsh-shadcn の作者なので、ほかのライブラリのほうが合う場合はそう書いています。ほかのライブラリに関する記述は、2026 年 12 月 29 日に確認した各プロジェクトのページに基づきます。

| | 記述言語 | 対象 | 見た目 | インストール | ライセンス |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Rust と TSX のアプリ | shadcn/ui の見た目。クラスとテーマも shadcn/ui のもの | `cargo add nsh-shadcn` または `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | TSX アプリ | shadcn、Apple、Material、WinUI など複数のテーマ | `nsh add github:aningdev/shadcn-nsh`、またはソースをアプリにコピーする CLI | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Rust と TSX のアプリ | ニュートラル。デザイントークンで変更 | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript と Rust | Rust と TSX のアプリ | なし。自分で描画する | `cargo add nsh-ui-sdk` または `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | TSX アプリ（公式の例による） | フラットでインダストリアル。10 種類のテーマ | Git サブモジュール | MIT |

## どれをいつ選ぶか

**nsh-shadcn** は Rust 版の shadcn/ui です。使い慣れたコンポーネントとクラスをネイティブコントロールで描画し、Rust アプリに JavaScript は入りません。表の中で、Rust で書かれていて、かつ shadcn/ui の移植でもあるライブラリはこれだけです。次のような場合に選んでください。

- **すでに知っていることを活かしたい。** パーツ、バリアント、Tailwind のクラスは shadcn と同じです。そのため、自分やコーディングエージェントが持つ shadcn/ui の知識をそのまま使え、shadcn のテーマエディターや tweakcn からエクスポートしたテーマも動きます。
- **1 つの言語でアプリを書きたい。** Rust アプリなら、UI、状態、ロジックをすべて Rust で書け、JavaScript エンジンは不要です。
- **AI アプリを作りたい。** チャットの吹き出し、Markdown のストリーミング表示、ツール呼び出し、コードブロックに加え、[出発点になるチャットアプリ](guides/ai-chat-app/)があります。

まだ新しいライブラリで、バージョンは 0.1、主な作者は 1 人です。

**shadcn-nsh** は、アプリが TSX で、Rust なしでビルドしたい場合、各プラットフォームになじむ見た目にしたい場合、またはコンポーネントのソースをアプリに取り込んで編集したい場合に向いています。ツリー、エディター、ターミナルなど、shadcn/ui にないコンポーネントもあります。

**nsh-ui** は、独自の見た目にしたく、クラスを書くよりトークンを設定したい場合に向いています。少数のトークンを変えるだけで、すべてのコンポーネントの形が変わります。ツリー、ファイルアップロード、数値入力、ステッパーがあります。NSH の公式ライブラリで、自らをプレアルファと位置付けています。

**nsh-ui-sdk** は、デザインがすでにあって動作だけが必要な場合や、AI エージェントにアプリを操作させたい場合に向いています。画面上のコントロールをエージェントに説明する機能があります。動作だけなら [nsh-base](https://crates.io/crates/nsh-base) もあり、上に挙げたスタイル付きのライブラリはこれを土台にしています。

**ELY NSH UI** は、その見た目が気に入った場合に向いています。コンポーネントの数は群を抜いて多く、金融や物流など特定の業界向けのものも多数あります。

Omarchy デスクトップの見た目にするなら、同じく Rust で書かれた [nsh-omarchy](https://github.com/native-shell/nsh-omarchy) があります。

スタイル付きのライブラリは、1 つのアプリにつき 1 つだけ選んでください。2 つ使うと、サイズ、色、ポップアップが 2 組になり、見た目が揃いません。

## nsh-shadcn と shadcn-nsh のどちらを選ぶか

名前は似ていますが、別々のプロジェクトです。違いは記述言語にあります。

- **nsh-shadcn は Rust のクレートです。** Rust アプリは JavaScript エンジンなしで呼び出せ、TSX アプリは import して使えます。shadcn/ui に忠実です。
- **shadcn-nsh は TypeScript です。** TSX アプリから Rust ツールチェーンなしで使えます。独自のデザインシステムであり、shadcn はそのテーマの 1 つです。

Rust のビューに TSX コンポーネントを入れることはできません。Rust アプリで TSX を表示できるのは画面全体としてだけで、その場合は実行用の QuickJS エンジンを同梱することになります。したがって、UI を Rust で書くなら、Rust で書かれたライブラリ、つまり nsh-shadcn か nsh-ui を選んでください。

## Rust のライブラリのほうが速いのか

NSH 自身の測定によれば、コンポーネントは速くなります。NSH は、Apple シリコン上の TSX アプリで [Rust と TSX で書いた 200 個のボタン](https://nsh.dev/docs/performance)を比較しました。

| | JavaScript の時間（Rust のボタン） | JavaScript の時間（TSX のボタン） |
|---|---|---|
| 最初のフレーム | 1.32 ms | 2.32 ms |
| 200 個のタイトルをすべて更新 | 0.42 ms | 0.77 ms |

これは NSH が以前のバージョンのランタイムで測定した値なので、現在の数値ではなく傾向として見てください。全体を Rust で書いたアプリでは JavaScript がまったく動きません。NSH のドキュメントは、これをアプリの最も速い書き方としています。

速さを理由に選ぶ前に、知っておきたいことが 3 つあります。

- **違いを感じないかもしれません。** どちらでも、200 個のボタンにかかる時間は数ミリ秒です。差が効いてくるのは、コンポーネントが多い画面や更新が頻繁な画面です。
- **TSX アプリで Rust のコンポーネントを使うと、サイズが増えます。** NSH の[パフォーマンスレポート](https://nsh.dev/docs/performance-report)では、Linux 向けの hello world のアーカイブは、TSX で 10.8 MB、Rust で 11.1 MB、Rust クレートを加えた TSX で 19.7 MB です。
- **これらのライブラリ同士を比較した測定は、私たちの知る限りありません。** nsh-shadcn と nsh-ui はどちらも Rust なので、言語では優劣が決まりません。

## 必要な NSH のバージョン

NSH は変化が速く、あるリリース系列向けのライブラリは次の系列ではビルドできません。2026 年 12 月 29 日時点で、NSH の最新版は 0.11.1 です。nsh-shadcn 0.1.9 と shadcn-nsh 0.33 には 0.11.1 が必要で、nsh-ui 0.2 には 0.11.0 以降の 0.11 系が必要です。crates.io にある nsh-ui-sdk クレートの 0.15.1 は、まだ NSH 0.10 を要求します。バージョンを固定し、NSH とライブラリは一緒に更新してください。

## nsh-shadcn を試す

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

先に見てみたい場合は、[すべてのコンポーネント](components/)をブラウザーで実際に動かせます。何か作ってみるなら、[shadcn/ui で作る Rust デスクトップアプリ](guides/rust-desktop-app/)に沿って進めてください。NSH を使うかどうかまだ決めていない場合は、[Rust で shadcn/ui を使う: 選択肢の比較](blog/shadcn-ui-in-rust/)をご覧ください。
