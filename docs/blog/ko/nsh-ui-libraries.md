---
title: NSH(Native Shell)에는 어떤 UI 라이브러리를 써야 할까요?
description: Rust로 작성하는 앱이나 shadcn/ui처럼 보여야 하는 앱에는 nsh-shadcn을 사용하세요. Rust 툴체인 없이 만드는 TSX 앱에는 shadcn-nsh, 디자인 토큰으로 자신만의 모양을 만들려면 nsh-ui, 모든 것을 직접 그리려면 nsh-ui-sdk나 nsh-base가 맞습니다.
english: 1f7494e8b996
---

[NSH](https://nsh.dev)(Native Shell)는 동작은 제공하지만 모양은 제공하지 않습니다. `nsh-base`에 셀렉트나 다이얼로그의 포커스, 키보드, 팝업 처리가 들어 있고, 스타일은 라이브러리에 맡깁니다. 이 글에서는 그런 라이브러리를 비교합니다. 그중 하나인 nsh-shadcn의 제작자가 쓴 글이므로, 다른 라이브러리가 더 잘 맞는 경우도 밝힙니다. 다른 라이브러리에 관한 내용은 2026년 12월 29일에 각 프로젝트의 페이지에서 읽은 것입니다.

| | 작성 언어 | 대상 | 모양 | 설치 | 라이선스 |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Rust 및 TSX 앱 | shadcn/ui의 모양. 클래스와 테마도 shadcn/ui의 것 | `cargo add nsh-shadcn` 또는 `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | TSX 앱 | 여러 테마: shadcn, Apple, Material, WinUI 등 | `nsh add github:aningdev/shadcn-nsh` 또는 소스를 앱에 복사하는 CLI | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Rust 및 TSX 앱 | 중립적이며 디자인 토큰으로 변경 | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript와 Rust | Rust 및 TSX 앱 | 없음. 직접 그립니다 | `cargo add nsh-ui-sdk` 또는 `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | TSX 앱(자체 예제 기준) | 플랫하고 인더스트리얼한 스타일, 테마 10개 | Git 서브모듈 | MIT |

## 언제 무엇을 선택할까요?

**nsh-shadcn**은 Rust용 shadcn/ui입니다. 익숙한 컴포넌트와 클래스를 네이티브 컨트롤로 그리며, Rust 앱에는 JavaScript가 들어가지 않습니다. 표에 있는 라이브러리 중 Rust로 작성되었으면서 shadcn/ui를 포팅한 것은 nsh-shadcn뿐입니다. 다음과 같은 경우에 선택하세요.

- **이미 아는 것을 활용하고 싶을 때.** 구성 요소, variant, Tailwind 클래스가 shadcn의 것이므로 여러분이나 코딩 에이전트가 shadcn/ui에 대해 아는 것이 그대로 통합니다. shadcn의 테마 편집기나 tweakcn에서 내보낸 테마도 쓸 수 있습니다.
- **한 언어로 앱을 만들 때.** Rust 앱은 인터페이스, 상태, 로직이 모두 Rust로 되어 있고 JavaScript 엔진이 없습니다.
- **AI 앱을 만들 때.** 채팅 말풍선, 스트리밍되는 Markdown, 도구 호출, 코드 블록이 있고, [출발점으로 삼을 채팅 앱](guides/ai-chat-app/)도 있습니다.

아직 버전 0.1인 초기 프로젝트이고, 주 개발자는 한 명입니다.

**shadcn-nsh**는 앱이 TSX이고 Rust 없이 빌드해야 할 때, 각 플랫폼에 어울리는 모양이어야 할 때, 또는 컴포넌트 소스를 앱에 두고 직접 수정하고 싶을 때 선택하세요. 트리, 에디터, 터미널처럼 shadcn/ui에 없는 컴포넌트도 있습니다.

**nsh-ui**는 자신만의 모양을 원하고 클래스를 쓰기보다 토큰을 설정하는 편이 좋을 때 선택하세요. 토큰 몇 개로 모든 컴포넌트의 모양이 바뀝니다. 트리, 파일 업로드, 숫자 입력, 스테퍼가 있습니다. NSH의 공식 라이브러리이며, 스스로 프리알파라고 밝히고 있습니다.

**nsh-ui-sdk**는 이미 디자인이 있어 동작만 필요할 때, 또는 AI 에이전트가 앱을 조작해야 할 때 선택하세요. 화면에 있는 컨트롤을 에이전트에게 설명해 줍니다. 동작만 필요하다면 [nsh-base](https://crates.io/crates/nsh-base)도 있습니다. 위에서 소개한 스타일이 있는 라이브러리들이 이를 기반으로 합니다.

**ELY NSH UI**는 그 모양이 마음에 들 때 선택하세요. 컴포넌트 수가 단연 가장 많고, 그중 상당수는 금융이나 물류처럼 특정 산업을 위한 것입니다.

Omarchy 데스크톱의 모양을 원한다면 역시 Rust로 작성된 [nsh-omarchy](https://github.com/native-shell/nsh-omarchy)가 있습니다.

스타일이 있는 라이브러리는 앱마다 하나만 선택하세요. 두 개를 쓰면 크기, 색상, 팝업도 두 벌이 되어 서로 어울리지 않습니다.

## nsh-shadcn과 shadcn-nsh 중 무엇을 쓸까요?

이름은 비슷하지만 서로 다른 프로젝트입니다. 차이는 작성된 언어에 있습니다.

- **nsh-shadcn은 Rust 크레이트입니다.** Rust 앱은 JavaScript 엔진 없이 이를 호출하고, TSX 앱은 import합니다. shadcn/ui를 충실히 따릅니다.
- **shadcn-nsh는 TypeScript입니다.** TSX 앱이 Rust 툴체인 없이 사용합니다. 독자적인 디자인 시스템이며 shadcn은 여러 테마 중 하나입니다.

Rust 뷰 안에는 TSX 컴포넌트를 넣을 수 없습니다. Rust 앱에서 TSX는 화면 전체로만 표시할 수 있고, 그러면 이를 실행할 QuickJS 엔진이 앱에 포함됩니다. 따라서 인터페이스를 Rust로 작성한다면 Rust로 작성된 라이브러리인 nsh-shadcn이나 nsh-ui를 선택하세요.

## Rust로 작성된 라이브러리가 더 빠른가요?

NSH가 직접 측정한 결과에 따르면 컴포넌트는 더 빠릅니다. NSH는 Apple Silicon에서 실행한 TSX 앱으로 [Rust로 작성한 버튼 200개와 TSX로 작성한 버튼 200개](https://nsh.dev/docs/performance)를 비교했습니다.

| | JavaScript 시간, Rust 버튼 | JavaScript 시간, TSX 버튼 |
|---|---|---|
| 첫 프레임 | 1.32 ms | 2.32 ms |
| 제목 200개 모두 업데이트 | 0.42 ms | 0.77 ms |

NSH가 이전 버전의 런타임에서 측정한 값이므로 현재 수치가 아니라 경향으로 보세요. 처음부터 끝까지 Rust로 작성한 앱은 JavaScript를 전혀 실행하지 않으며, NSH 문서는 이를 앱을 작성하는 가장 빠른 방법이라고 설명합니다.

속도를 기준으로 선택하기 전에 알아 둘 점이 세 가지 있습니다.

- **차이를 느끼지 못할 수도 있습니다.** 어느 쪽이든 버튼 200개에 걸리는 시간은 몇 밀리초입니다. 컴포넌트가 많거나 업데이트가 잦은 화면에서 의미가 있습니다.
- **TSX 앱에서 Rust 컴포넌트를 쓰면 용량이 늘어납니다.** NSH의 [성능 보고서](https://nsh.dev/docs/performance-report)에 따르면 Linux용 hello world 아카이브는 TSX가 10.8 MB, Rust가 11.1 MB, Rust 크레이트를 쓴 TSX가 19.7 MB입니다.
- **이 라이브러리들을 서로 비교해 측정한 결과는 없습니다.** 적어도 저희가 아는 한 그렇습니다. nsh-shadcn과 nsh-ui는 둘 다 Rust이므로 언어로는 우열을 가릴 수 없습니다.

## 어떤 NSH 버전이 필요한가요?

NSH는 빠르게 바뀌며, 한 릴리스 계열에 맞춰 만든 라이브러리는 다음 계열에서 빌드되지 않습니다. 2026년 12월 29일 기준 최신 NSH는 0.11.1입니다. nsh-shadcn 0.1.9과 shadcn-nsh 0.33에는 0.11.1이 필요하고, nsh-ui 0.2에는 0.11.0 또는 그 이후의 0.11 릴리스가 필요합니다. crates.io에 있는 nsh-ui-sdk 크레이트 0.15.1은 아직 NSH 0.10을 요구합니다. 버전을 고정하고, NSH와 라이브러리를 함께 업데이트하세요.

## nsh-shadcn 사용해 보기

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

먼저 둘러봐도 좋습니다. [모든 컴포넌트](components/)를 브라우저에서 바로 실행해 볼 수 있습니다. 직접 무언가를 만들어 보려면 [shadcn/ui로 Rust 데스크톱 앱 만들기](guides/rust-desktop-app/)를 따라 해 보세요. 아직 NSH를 쓰기로 정하지 않았다면 [Rust에서 shadcn/ui를 쓰는 방법](blog/shadcn-ui-in-rust/)을 읽어 보세요.
