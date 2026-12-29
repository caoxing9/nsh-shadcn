---
title: Rust에서 shadcn/ui를 쓰는 방법
description: Rust 앱에 shadcn/ui의 모양을 입히는 방법인 nsh-shadcn, GPUI Kit, Dioxus components, 그리고 Tauri에서 쓰는 원본을 비교합니다. 각각 무엇으로 그리고, 어디서 실행되며, 언제 선택하면 좋은지 설명합니다.
english: f12c0c0cd40c
---

shadcn/ui는 브라우저용 React 컴포넌트입니다. Rust 앱을 shadcn/ui처럼 보이게 하는 방법은 크게 네 가지입니다. 그중 하나인 nsh-shadcn의 제작자가 쓴 글이므로, 다른 방법이 더 잘 맞는 경우도 밝힙니다. 다른 프로젝트에 관한 내용은 2026년 12월에 각 프로젝트의 페이지에서 읽은 것입니다.

| | 그리는 방식 | 실행 환경 | 작성 언어 | shadcn/ui |
|---|---|---|---|---|
| [NSH](https://github.com/longbridge/nsh) 기반 **nsh-shadcn** | 네이티브 뷰: AppKit, UIKit, Android, Win32, GTK 4. 웹에서는 HTML | macOS, Windows, Linux, iOS, Android, 웹 | Rust 또는 TSX | 포팅: shadcn의 클래스, 구성 요소, props, 테마를 그대로 사용 |
| [GPUI Kit](https://github.com/longbridge/gpui-component)(gpui-component) | GPUI, GPU로 렌더링 | macOS, Windows, Linux, WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | 웹 뷰. WGPU 또는 Freya는 실험적 | 웹, macOS, Windows, Linux, iOS, Android | Rust(`rsx!`) | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri)와 shadcn/ui 원본 | 시스템 웹 뷰 | Windows, macOS, Linux, iOS, Android | UI는 TypeScript, 그 뒤는 Rust | 원본 |

## 언제 무엇을 선택할까요?

**nsh-shadcn**은 데스크톱과 휴대폰에서 네이티브 뷰와 shadcn의 모양이 모두 필요할 때, 또는 팀(이나 팀의 코딩 에이전트)이 shadcn/ui를 알고 있을 때 선택하세요. 클래스 문자열과 구성 요소가 같습니다. 아직 버전 0.1인 초기 프로젝트이고 NSH도 마찬가지이므로, 버전이 올라가면 변경이 있을 것으로 예상하세요.

**GPUI Kit**은 에디터나 트레이딩 화면처럼 그릴 것이 많은 데스크톱 앱에 맞습니다. GPUI는 모든 픽셀을 직접 그리므로 앱이 어디서나 똑같이 보이며, 플랫폼의 컨트롤은 사용하지 않습니다.

**Dioxus**는 앱이 웹사이트에 가깝거나, HTML과 CSS를 바탕으로 React의 모델을 Rust에서 쓰고 싶을 때 선택하세요.

**Tauri**는 이미 shadcn/ui를 쓰는 React 앱이 있거나, Rust에 대안이 없는 웹 라이브러리가 필요할 때 선택하세요. 진짜 shadcn/ui를 쓸 수 있고, 웹 뷰도 함께 따라옵니다.

## shadcn의 모양이 필요 없다면

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced), [Slint](https://github.com/slint-ui/slint)는 저마다의 모양을 갖춘, 자리 잡은 Rust GUI 라이브러리입니다. shadcn/ui가 필수 조건이 아니라면 이 중에서 선택하세요. egui는 도구와 디버그 패널에, iced는 Elm 스타일의 앱에, Slint는 자체 마크업 언어로 만드는 UI에 맞으며 임베디드 기기에서도 쓸 수 있습니다.

Leptos와 Yew용으로는 [shadcn/ui 포팅](https://github.com/RustForWeb/shadcn-ui)이 있었지만, 저장소가 2026년 2월에 보관 처리되었습니다.

## nsh-shadcn은 얼마나 비슷한가요?

각 컴포넌트를 브라우저에서 그린 shadcn의 마크업과 나란히 놓고 라이트와 다크에서 비교합니다. CSS가 하는 일을 NSH가 할 수 없는 경우에는 컴포넌트 페이지의 “NSH에서 다른 점”에 차이를 적어 둡니다. 빠진 것은 react-hook-form을 감싼 래퍼인 `form`입니다.

## 사용해 보기

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

먼저 둘러봐도 좋습니다. [모든 컴포넌트](components/)를 브라우저에서 바로 실행해 볼 수 있습니다. 직접 무언가를 만들어 보려면 [shadcn/ui로 Rust 데스크톱 앱 만들기](guides/rust-desktop-app/)를 따라 해 보세요.
