---
title: shadcn/ui in Rust: die Möglichkeiten
description: So bekommt eine Rust-App den Look von shadcn/ui: nsh-shadcn, GPUI Kit, Dioxus components oder das Original in Tauri. Womit sie zeichnen, wo sie laufen und wann welche Lösung passt.
english: f12c0c0cd40c
---

shadcn/ui besteht aus React-Komponenten für den Browser. Für eine Rust-App, die so aussehen soll, gibt es vier
Hauptwege. Diese Seite stammt von den Autoren eines davon, nsh-shadcn, und sagt deshalb auch, wann ein anderer besser
passt. Die Angaben zu den anderen stammen von deren eigenen Seiten, Stand Dezember 2026.

| | Zeichnet mit | Läuft auf | Sie schreiben | shadcn/ui |
|---|---|---|---|---|
| **nsh-shadcn** auf [NSH](https://github.com/longbridge/nsh) | Native Views: AppKit, UIKit, Android, Win32, GTK 4; im Web HTML | macOS, Windows, Linux, iOS, Android, Web | Rust oder TSX | Eine Portierung: Klassen, Teile, Props und Themes von shadcn |
| [GPUI Kit](https://github.com/longbridge/gpui-component) (gpui-component) | GPUI, auf der GPU | macOS, Windows, Linux, WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | Eine WebView; experimentell WGPU oder Freya | Web, macOS, Windows, Linux, iOS, Android | Rust (`rsx!`) | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) mit shadcn/ui selbst | Die WebView des Systems | Windows, macOS, Linux, iOS, Android | TypeScript für die UI, dahinter Rust | Das Original |

## Wann was passt

**nsh-shadcn**, wenn die App native Views und den Look von shadcn haben soll, auf dem Desktop und auf Smartphones, oder
wenn das Team (oder sein Coding-Agent) shadcn/ui kennt: Klassenstrings und Teile sind dieselben. Es ist jung und steht bei
Version 0.1, und auch NSH ist jung: Rechnen Sie mit Änderungen zwischen den Versionen.

**GPUI Kit**, für eine Desktop-App, die viel zeichnet, etwa einen Editor oder eine Trading-Oberfläche. GPUI zeichnet jedes
Pixel selbst. Die App sieht deshalb überall gleich aus und verwendet nicht die Steuerelemente der Plattform.

**Dioxus**, wenn die App hauptsächlich eine Website ist oder wenn Sie das Modell von React in Rust möchten, mit HTML und
CSS darunter.

**Tauri**, wenn Sie schon eine React-App mit shadcn/ui haben oder eine Web-Bibliothek brauchen, für die es in Rust kein
Gegenstück gibt. Sie bekommen das echte shadcn/ui und damit auch eine WebView.

## Ohne den Look von shadcn

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced) und [Slint](https://github.com/slint-ui/slint)
sind etablierte GUI-Bibliotheken für Rust mit eigenem Look. Nehmen Sie eine davon, wenn shadcn/ui keine Voraussetzung ist:
egui für Tools und Debug-Panels, iced für eine App im Stil von Elm, Slint für eine UI in einer eigenen Markup-Sprache, auch
auf Embedded-Geräten.

Für Leptos und Yew gab es eine [Portierung von shadcn/ui](https://github.com/RustForWeb/shadcn-ui); ihr Repository wurde im
Februar 2026 archiviert.

## Wie nah ist nsh-shadcn am Original?

Jede Komponente wird neben dem Markup von shadcn im Browser gezeichnet, hell und dunkel, und verglichen. Wo NSH nicht kann,
was CSS kann, nennt die Seite der Komponente den Unterschied unter „Abweichungen in NSH“. Was fehlt: `form`, ein Wrapper um
react-hook-form.

## Ausprobieren

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Oder sehen Sie sich erst um: [Alle Komponenten](components/) laufen live im Browser. Wenn Sie etwas damit bauen möchten,
folgen Sie der Anleitung [Eine Desktop-App in Rust mit shadcn/ui bauen](guides/rust-desktop-app/).
