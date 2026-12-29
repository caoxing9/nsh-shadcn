---
title: shadcn/ui на Rust: какие есть варианты
description: Как придать приложению на Rust вид shadcn/ui: nsh-shadcn, GPUI Kit, компоненты Dioxus или оригинал в Tauri. Чем каждый вариант рисует, где работает и когда его выбирать.
english: f12c0c0cd40c
---

shadcn/ui — это компоненты React для браузера. У приложения на Rust, которое должно выглядеть так же, есть четыре основных
пути. Эту страницу написали авторы одного из них, nsh-shadcn, поэтому здесь сказано, когда лучше подходит другой. Сведения о
других проектах взяты с их собственных страниц по состоянию на декабрь 2026 года.

| | Чем рисует | Где работает | На чём вы пишете | shadcn/ui |
|---|---|---|---|---|
| **nsh-shadcn** на [NSH](https://github.com/longbridge/nsh) | Нативные элементы: AppKit, UIKit, Android, Win32, GTK 4; в вебе — HTML | macOS, Windows, Linux, iOS, Android, веб | Rust или TSX | Порт: собственные классы, части, пропсы и темы shadcn |
| [GPUI Kit](https://github.com/longbridge/gpui-component) (gpui-component) | GPUI, на GPU | macOS, Windows, Linux, WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Компоненты Dioxus](https://github.com/DioxusLabs/components) | WebView; экспериментально WGPU или Freya | Веб, macOS, Windows, Linux, iOS, Android | Rust (`rsx!`) | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) с самим shadcn/ui | Системный WebView | Windows, macOS, Linux, iOS, Android | TypeScript для интерфейса, Rust под ним | Оригинал |

## Когда что выбирать

**nsh-shadcn** — если приложению нужны нативные элементы и вид shadcn на десктопе и на телефонах или если команда (либо её
ИИ-агент) знает shadcn/ui: строки классов и части те же. Проект молодой, версии 0.1, как и сама NSH: ожидайте изменений между
версиями.

**GPUI Kit** — для десктопного приложения, которое много рисует, например редактора или торгового терминала. GPUI сам рисует
каждый пиксель, поэтому приложение везде выглядит одинаково и не использует элементы управления платформы.

**Dioxus** — если приложение по большей части сайт или если вам нужна модель React на Rust поверх HTML и CSS.

**Tauri** — если у вас уже есть приложение на React с shadcn/ui или нужна веб-библиотека, у которой нет аналога на Rust. Вы
получаете настоящий shadcn/ui, а вместе с ним и WebView.

## Без вида shadcn

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced) и [Slint](https://github.com/slint-ui/slint) —
устоявшиеся GUI-библиотеки для Rust с собственным видом. Выбирайте одну из них, если shadcn/ui не обязателен: egui — для
инструментов и отладочных панелей, iced — для приложения в стиле Elm, Slint — для интерфейса на собственном языке разметки, в
том числе на встраиваемых устройствах.

Для Leptos и Yew существовал [порт shadcn/ui](https://github.com/RustForWeb/shadcn-ui); его репозиторий заархивирован в
феврале 2026 года.

## Насколько близок nsh-shadcn?

Каждый компонент рисуется рядом с собственной разметкой shadcn в браузере, в светлой и тёмной теме, и сравнивается с ней. Если
NSH не может того, что делает CSS, отличие указано на странице компонента в разделе «Отличия в NSH». Чего нет: `form`, обёртки
над react-hook-form.

## Попробуйте

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Или сначала посмотрите: [все компоненты](components/) работают прямо в браузере. Чтобы собрать с ними что-то своё, откройте
руководство [Десктопное приложение на Rust с shadcn/ui](guides/rust-desktop-app/).
