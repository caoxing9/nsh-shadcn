---
title: shadcn/ui en Rust: las opciones
description: Cómo dar a una app en Rust el aspecto de shadcn/ui: nsh-shadcn, GPUI Kit, Dioxus components o el original en Tauri. Con qué dibuja cada opción, dónde funciona y cuándo elegirla.
english: f12c0c0cd40c
---

shadcn/ui son componentes de React para el navegador. Una app en Rust que deba tener su aspecto tiene cuatro caminos
principales. Esta página la escriben los autores de uno de ellos, nsh-shadcn, así que indica cuándo conviene más otro. Lo
que dice de los demás procede de sus propias páginas, consultadas en diciembre de 2026.

| | Dibuja con | Funciona en | Escribes | shadcn/ui |
|---|---|---|---|---|
| **nsh-shadcn** sobre [NSH](https://github.com/longbridge/nsh) | Vistas nativas: AppKit, UIKit, Android, Win32, GTK 4; HTML en la web | macOS, Windows, Linux, iOS, Android, web | Rust o TSX | Un port: las mismas clases, partes, props y temas de shadcn |
| [GPUI Kit](https://github.com/longbridge/gpui-component) (gpui-component) | GPUI, en la GPU | macOS, Windows, Linux, WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | Un web view; WGPU o Freya de forma experimental | Web, macOS, Windows, Linux, iOS, Android | Rust (`rsx!`) | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) con el propio shadcn/ui | El web view del sistema | Windows, macOS, Linux, iOS, Android | TypeScript para la UI, con Rust detrás | El original |

## Cuándo elegir cada una

**nsh-shadcn**, cuando la app debe tener vistas nativas y el aspecto de shadcn, en el escritorio y en teléfonos, o cuando
el equipo (o su agente de programación) conoce shadcn/ui: las cadenas de clases y las partes son las mismas. Es un
proyecto joven, en la versión 0.1, y NSH también lo es: cuenta con cambios entre versiones.

**GPUI Kit**, para una app de escritorio que dibuja mucho, como un editor o una pantalla de trading. GPUI dibuja cada
píxel por sí mismo, así que la app se ve igual en todas partes y no usa los controles de la plataforma.

**Dioxus**, cuando la app es sobre todo un sitio web, o cuando quieres el modelo de React en Rust con HTML y CSS por
debajo.

**Tauri**, cuando ya tienes una app de React con shadcn/ui o necesitas una biblioteca web que no tiene equivalente en
Rust. Obtienes el shadcn/ui real y, con él, un web view.

## Sin el aspecto de shadcn

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced) y [Slint](https://github.com/slint-ui/slint)
son bibliotecas de GUI para Rust consolidadas, con su propio aspecto. Elige una de ellas si shadcn/ui no es un requisito:
egui para herramientas y paneles de depuración, iced para una app al estilo de Elm, Slint para una UI en su propio
lenguaje de marcado, también en dispositivos embebidos.

Para Leptos y Yew había un [port de shadcn/ui](https://github.com/RustForWeb/shadcn-ui); su repositorio se archivó en
febrero de 2026.

## ¿Cuánto se parece nsh-shadcn?

Cada componente se dibuja junto al marcado de shadcn en un navegador, en claro y en oscuro, y se compara. Cuando NSH no
puede hacer lo que hace CSS, la página del componente indica la diferencia en «En qué difiere NSH». Lo que falta: `form`,
que es un wrapper de react-hook-form.

## Probarlo

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

O mira primero: [todos los componentes](components/) funcionan en vivo en el navegador. Para hacer algo con ellos, sigue
[Crear una app de escritorio en Rust con shadcn/ui](guides/rust-desktop-app/).
