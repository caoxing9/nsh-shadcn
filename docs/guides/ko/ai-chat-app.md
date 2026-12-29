---
title: 네이티브 AI 채팅 앱 만들기
description: shadcn/ui의 채팅 컴포넌트로 만드는 데스크톱 및 모바일 채팅 클라이언트입니다. 답변을 Markdown으로 스트리밍하고, 생각 과정과 도구 호출, 사용자에게 하는 질문을 표시하며, OpenAI 채팅 API를 제공하는 모든 서버에 연결할 수 있습니다.
english: 9caada6e1fc4
---

이 가이드는 이미 동작하는 채팅 앱에서 출발해, 연결할 모델, 모델이 호출할 수 있는 도구, 답변을 그리는 방식을 어디서 바꾸는지 설명합니다. 앱은 [NSH](https://nsh.dev) 기반 TSX로 작성되어 있고, 컴포넌트는 Rust 크레이트가 제공하는 네이티브 뷰입니다.

[Rust](https://rustup.rs)와 [NSH CLI](https://nsh.dev/docs/installation)가 필요합니다.

## 앱 시작하기

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

처음에는 네트워크가 필요 없는 데모 모델이 답하므로 모든 기능을 바로 써 볼 수 있습니다. 스트리밍되는 답변, 모델의 생각 과정, 도구 호출, 모델이 사용자에게 하는 질문이 모두 나옵니다.

## 모델 연결하기

앱에서 설정을 열고 OpenAI 채팅 API를 제공하는 서버를 선택하세요. 같은 컴퓨터에서 실행 중인 [Ollama](https://ollama.com)라면 주소는 `http://localhost:11434/v1`입니다. 키는 메모리에만 보관되며 앱을 닫으면 사라집니다. 키를 저장해 두려면 앱 설정이 아니라 플랫폼이 비밀 정보를 보관하는 곳에 저장하세요.

모델은 `reply`가 텍스트, 생각 과정, 도구 호출을 조각 단위로 내보내는 객체입니다. 다른 API를 쓰는 모델은 `model/types.ts`의 `Model`을 따르는 파일을 `model/`에 추가하면 됩니다.

```tsx
{{ templates/chat/model/types.ts }}
```

## 모델에 도구 제공하기

`model/tools.ts`에는 모델이 호출할 수 있는 도구가 있습니다. 도구마다 설명, JSON Schema로 쓴 매개변수, 실행할 함수를 정의합니다. 앱에는 `current_time`과 `ask_user` 두 가지가 있습니다. 두 번째 도구는 아무것도 실행하지 않습니다. 앱이 [Questionnaire](components/questionnaire/)로 질문을 그리고 사용자의 답을 모델에 돌려줍니다.

파일처럼 무언가를 변경하는 도구는 먼저 사용자에게 확인을 받아야 합니다. 모델은 자신이 읽은 텍스트에 속아 도구를 호출할 수 있습니다.

## 답변 그리기

답변은 여러 부분으로 이루어진 목록이고, 부분마다 담당하는 컴포넌트가 있습니다.

| 부분 | 컴포넌트 |
|---|---|
| 텍스트 | [Markdown](components/markdown/): 작성되는 동안 `streaming` |
| 생각 과정과 도구 호출 | [Trace](components/trace/): 펼칠 수 있는 한 줄 |
| 질문 | [Questionnaire](components/questionnaire/) |
| 텍스트 안의 코드 | Markdown 안에서 [Code Block](components/code-block/)의 모양으로 표시 |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

답변에 있는 링크는 여러분이 아니라 모델이 쓴 텍스트입니다. 그래서 앱은 `http`와 `https` 주소만 엽니다.

목록 자체는 [Message Scroller](components/message-scroller/)입니다. 답변이 길어지면 따라 내려가고, 읽는 사람이 위로 스크롤하면 따라가기를 멈춥니다.

## 테스트하기

`tests/app.test.tsx`는 데모 모델로 앱 전체를 실행합니다. 스트리밍되는 답변, 중지, 질문에 답하기, 대화 삭제를 확인합니다. `nsh test`에는 네트워크도 키도 필요 없습니다.

## Rust에서

컴포넌트는 Rust에서도 같습니다(`ui::markdown(..)`, `ui::trace()`, `ui::use_questionnaire()`). 앱을 TSX로 작성한 이유는 하나입니다. NSH 0.11에서 Rust의 `fetch`는 본문 전체를 한꺼번에 돌려주고, TSX에서만 답변을 조각조각 받을 수 있기 때문입니다. Rust 앱에서는 별도의 HTTP 클라이언트로 스트리밍할 수 있습니다.

## 다음 단계

- [모든 컴포넌트](components/): 바로 실행해 볼 수 있습니다
- [Rust 데스크톱 앱](guides/rust-desktop-app/)
