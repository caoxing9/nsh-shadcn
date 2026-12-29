---
title: shadcn/ui em Rust: as opções
description: Como dar a um app em Rust o visual do shadcn/ui: nsh-shadcn, GPUI Kit, Dioxus components ou o original no Tauri. Com o que cada um desenha, onde roda e quando escolher.
english: f12c0c0cd40c
---

O shadcn/ui é um conjunto de componentes React para o navegador. Um app em Rust que deva ter esse visual tem quatro
caminhos principais. Esta página foi escrita pelos autores de um deles, o nsh-shadcn, e por isso diz quando outro é mais
adequado. O que ela diz sobre os outros vem das páginas deles, lidas em dezembro de 2026.

| | Desenha com | Roda em | Você escreve | shadcn/ui |
|---|---|---|---|---|
| **nsh-shadcn** no [NSH](https://github.com/longbridge/nsh) | Views nativas: AppKit, UIKit, Android, Win32, GTK 4; HTML na web | macOS, Windows, Linux, iOS, Android, web | Rust ou TSX | Um port: as próprias classes, partes, props e temas do shadcn |
| [GPUI Kit](https://github.com/longbridge/gpui-component) (gpui-component) | GPUI, na GPU | macOS, Windows, Linux, WebAssembly | Rust | "UI design based on shadcn/ui" |
| [Dioxus components](https://github.com/DioxusLabs/components) | Uma web view; WGPU ou Freya em caráter experimental | Web, macOS, Windows, Linux, iOS, Android | Rust (`rsx!`) | "a shadcn style component library" |
| [Tauri](https://github.com/tauri-apps/tauri) com o próprio shadcn/ui | A web view do sistema | Windows, macOS, Linux, iOS, Android | TypeScript na UI, Rust por trás | O original |

## Quando escolher cada um

**nsh-shadcn**, quando o app deve ter views nativas e o visual do shadcn, no desktop e no celular, ou quando a equipe (ou
o agente de código dela) conhece o shadcn/ui: as strings de classes e as partes são as mesmas. Ele é jovem, na versão
0.1, e o NSH também: espere mudanças entre as versões.

**GPUI Kit**, para um app desktop que desenha muito, como um editor ou uma tela de trading. O GPUI desenha ele mesmo cada
pixel, então o app tem a mesma aparência em todo lugar e não usa os controles da plataforma.

**Dioxus**, quando o app é principalmente um site, ou quando você quer o modelo do React em Rust com HTML e CSS por
baixo.

**Tauri**, quando você já tem um app React com shadcn/ui ou precisa de uma biblioteca web sem equivalente em Rust. Você
tem o shadcn/ui de verdade e, com ele, uma web view.

## Sem o visual do shadcn

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced) e [Slint](https://github.com/slint-ui/slint)
são bibliotecas de GUI consolidadas em Rust, cada uma com seu próprio visual. Escolha uma delas se o shadcn/ui não for um
requisito: egui para ferramentas e painéis de depuração, iced para um app no estilo do Elm, Slint para uma UI em uma
linguagem de marcação própria, inclusive em dispositivos embarcados.

Para Leptos e Yew, havia um [port do shadcn/ui](https://github.com/RustForWeb/shadcn-ui); o repositório foi arquivado em
fevereiro de 2026.

## Quão próximo é o nsh-shadcn?

Cada componente é desenhado ao lado da marcação do próprio shadcn em um navegador, nos modos claro e escuro, e comparado.
Onde o NSH não consegue fazer o que o CSS faz, a página do componente lista a diferença em “Onde o NSH difere”. O que não
existe: `form`, que é um wrapper em torno do react-hook-form.

## Experimente

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Ou veja antes: [todos os componentes](components/) rodam ao vivo no navegador. Para construir algo com eles, siga
[Crie um app desktop em Rust com shadcn/ui](guides/rust-desktop-app/).
