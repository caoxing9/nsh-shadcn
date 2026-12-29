---
title: ネイティブ AI チャットアプリを作る
description: shadcn/ui のチャットコンポーネントで作る、デスクトップとモバイル向けのチャットクライアントです。Markdown での応答のストリーミング、思考過程、ツール呼び出し、ユーザーへの質問に対応し、OpenAI のチャット API を備えた任意のサーバーに接続できます。
english: 9caada6e1fc4
---

このガイドでは、すでに動くチャットアプリを出発点に、接続するモデル、モデルが呼び出せるツール、応答の描画方法をどこで変更するかを説明します。アプリは [NSH](https://nsh.dev) 上の TSX で書かれており、コンポーネントは Rust のクレートが提供するネイティブビューです。

[Rust](https://rustup.rs) と [NSH CLI](https://nsh.dev/docs/installation) が必要です。

## アプリを作成する

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

最初は、ネットワークを必要としないデモモデルが応答します。そのため、応答のストリーミング、モデルの思考過程、ツール呼び出し、モデルからユーザーへの質問をすぐにすべて試せます。

## モデルに接続する

アプリの設定を開き、OpenAI のチャット API を備えたサーバーを選びます。同じマシンで動く [Ollama](https://ollama.com) の場合、アドレスは `http://localhost:11434/v1` です。キーはメモリにのみ保持され、アプリを閉じると消えます。キーを保存する場合は、アプリの設定ではなく、プラットフォームが機密情報を保管する場所に保存してください。

モデルは、`reply` がテキスト、思考過程、ツール呼び出しのチャンクを順に返すオブジェクトです。別の API を使うモデルは、`model/types.ts` の `Model` に従うファイルとして `model/` に追加します。

```tsx
{{ templates/chat/model/types.ts }}
```

## モデルにツールを渡す

モデルが呼び出せるものは `model/tools.ts` にあります。各ツールの説明、JSON Schema 形式のパラメーター、ツールを実行する関数です。このアプリには `current_time` と `ask_user` の 2 つがあります。後者は何も実行しません。アプリが [Questionnaire](components/questionnaire/) で質問を表示し、ユーザーの回答をモデルに返します。

ファイルなど、何かを変更するツールは、実行前にユーザーに確認する必要があります。モデルは、読み込んだテキストに誘導されてツールを呼び出してしまうことがあります。

## 応答を描画する

応答はパートのリストで、パートごとに対応するコンポーネントがあります。

| パート | コンポーネント |
|---|---|
| テキスト | [Markdown](components/markdown/)。書き込み中は `streaming` を指定します |
| 思考過程とツール呼び出し | [Trace](components/trace/)。1 行で表示し、開くと詳細が見られます |
| 質問 | [Questionnaire](components/questionnaire/) |
| テキスト内のコード | [Code Block](components/code-block/) の見た目で、Markdown の中に表示します |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

応答に含まれるリンクは、アプリの作者ではなくモデルが書いたテキストです。そのため、アプリは `http` と `https` のアドレスだけを開きます。

リスト自体は [Message Scroller](components/message-scroller/) です。応答が伸びるのに合わせてスクロールし、読んでいる人が上にスクロールすると追従を止めます。

## テストする

`tests/app.test.tsx` は、デモモデルを使ってアプリ全体を動かします。応答のストリーミング、停止、質問への回答、会話の削除を確認します。`nsh test` にはネットワークもキーも必要ありません。

## Rust で書く場合

Rust からも同じコンポーネントを使えます（`ui::markdown(..)`、`ui::trace()`、`ui::use_questionnaire()`）。このアプリが TSX で書かれている理由は 1 つです。NSH 0.11 の `fetch` は、Rust では本文全体をまとめて返し、応答を少しずつ受け取れるのは TSX だけだからです。Rust アプリでも、独自の HTTP クライアントを使えばストリーミングできます。

## 次のステップ

- [すべてのコンポーネント](components/): 実際に動かせます
- [Rust で作るデスクトップアプリ](guides/rust-desktop-app/)
