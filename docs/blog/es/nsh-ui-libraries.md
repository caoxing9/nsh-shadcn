---
title: ¿Qué biblioteca de UI usar con NSH (Native Shell)?
description: Para una app escrita en Rust, o que deba parecerse a shadcn/ui, usa nsh-shadcn. Para una app en TSX sin el toolchain de Rust, usa shadcn-nsh. Para un aspecto propio hecho con design tokens, usa nsh-ui. Para dibujarlo todo tú, usa nsh-ui-sdk o nsh-base.
english: 1f7494e8b996
---

[NSH](https://nsh.dev) (Native Shell) trae comportamiento, pero no aspecto: su `nsh-base` incluye el foco, el teclado y
los popups de un select o un diálogo, y deja los estilos a una biblioteca. Esta página compara esas bibliotecas. La
escriben los autores de una de ellas, nsh-shadcn, así que indica cuándo conviene más otra. Lo que dice de las demás
procede de sus propias páginas, consultadas el 29 de diciembre de 2026.

| | Escrita en | Para | Aspecto | Instalación | Licencia |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Apps en Rust y TSX | El de shadcn/ui, con sus propias clases y temas | `cargo add nsh-shadcn` o `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | Apps en TSX | Varios temas: shadcn, Apple, Material, WinUI y más | `nsh add github:aningdev/shadcn-nsh`, o una CLI que copia el código en tu app | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Apps en Rust y TSX | Neutro, se cambia con design tokens | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript y Rust | Apps en Rust y TSX | Ninguno: lo dibujas tú | `cargo add nsh-ui-sdk` o `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | Apps en TSX, en sus propios ejemplos | Plano e industrial, con 10 temas | Un submódulo de Git | MIT |

## Cuándo elegir cada una

**nsh-shadcn** es shadcn/ui para Rust: los componentes y las clases que conoces, dibujados con controles nativos, sin
JavaScript en una app en Rust. Es la única biblioteca de la tabla que está escrita en Rust y es a la vez un port de
shadcn/ui. Elígela por:

- **Lo que ya sabes.** Las partes, las variantes y las clases de Tailwind son las de shadcn, así que sirve lo que tú o un
  agente de programación ya saben de shadcn/ui, y funciona un tema exportado del editor de temas de shadcn o de tweakcn.
- **Una app en un solo lenguaje.** Una app en Rust tiene la interfaz, el estado y la lógica en Rust, y ningún motor de
  JavaScript.
- **Una app de IA.** Tiene burbujas de chat, Markdown en streaming, llamadas a herramientas y bloques de código, y
  [una app de chat como punto de partida](guides/ai-chat-app/).

Es un proyecto joven, en la versión 0.1, y tiene un autor principal.

**shadcn-nsh**, cuando la app está en TSX y debe compilarse sin Rust, cuando debe sentirse propia de cada plataforma o
cuando quieres tener el código de los componentes en tu app para editarlo. También tiene componentes que shadcn/ui no
tiene, como un árbol, un editor y una terminal.

**nsh-ui**, cuando quieres un aspecto propio y prefieres definir tokens a escribir clases: con unos pocos cambian todos
los componentes. Tiene un árbol, una subida de archivos, un campo numérico y un stepper. Es la biblioteca oficial de NSH
y se define como pre-alpha.

**nsh-ui-sdk**, cuando ya tienes un diseño y solo necesitas el comportamiento, o cuando un agente de IA debe manejar la
app: le describe al agente los controles que hay en pantalla. Solo para el comportamiento también está
[nsh-base](https://crates.io/crates/nsh-base), sobre la que se construyen las bibliotecas con estilos anteriores.

**ELY NSH UI**, cuando te gusta su aspecto. Es, con mucha diferencia, la que más componentes tiene, muchos de ellos para
un sector concreto, como las finanzas o la logística.

Para el aspecto del escritorio Omarchy está [nsh-omarchy](https://github.com/native-shell/nsh-omarchy), también en Rust.

Elige una sola biblioteca con estilos por app. Dos traen dos juegos de tamaños, colores y popups, que no encajarán entre
sí.

## ¿nsh-shadcn o shadcn-nsh?

Son proyectos independientes con nombres parecidos. La diferencia es el lenguaje en que están escritos:

- **nsh-shadcn es un crate de Rust.** Una app en Rust lo llama sin ningún motor de JavaScript en la app, y una app en TSX
  lo importa. Se ciñe a shadcn/ui.
- **shadcn-nsh es TypeScript.** Una app en TSX la usa sin el toolchain de Rust. Es un sistema de diseño propio, y shadcn
  es uno de sus temas.

Una vista de Rust no puede contener un componente TSX. Una app en Rust solo puede mostrar TSX como una pantalla
completa, y entonces lleva consigo el motor QuickJS para ejecutarlo. Por eso, para una interfaz escrita en Rust, elige
una biblioteca escrita en Rust: nsh-shadcn o nsh-ui.

## ¿Es más rápida una biblioteca en Rust?

Sus componentes sí, según las mediciones del propio NSH. NSH comparó
[200 botones escritos en Rust y en TSX](https://nsh.dev/docs/performance), en una app en TSX sobre Apple silicon:

| | Tiempo de JavaScript, botón en Rust | Tiempo de JavaScript, botón en TSX |
|---|---|---|
| Primer frame | 1.32 ms | 2.32 ms |
| Actualizar los 200 títulos | 0.42 ms | 0.77 ms |

NSH midió esto en una versión anterior de su runtime, así que tómalo como una tendencia y no como las cifras de hoy. Una
app escrita en Rust de principio a fin no ejecuta nada de JavaScript, y la documentación de NSH dice que es la forma más
rápida de escribir una app.

Tres cosas que conviene saber antes de elegir por velocidad:

- **Puede que no lo notes.** En ambos casos, 200 botones tardan unos pocos milisegundos. Importa en pantallas con muchos
  componentes o actualizaciones frecuentes.
- **Una app en TSX paga los componentes en Rust con tamaño.** En el
  [informe de rendimiento](https://nsh.dev/docs/performance-report) de NSH, un hola mundo para Linux es un archivo
  comprimido de 10.8 MB en TSX, 11.1 MB en Rust y 19.7 MB en TSX con un crate de Rust.
- **Estas bibliotecas no se han medido entre sí**, que sepamos. nsh-shadcn y nsh-ui están las dos en Rust, así que el
  lenguaje no sirve para decidir entre ellas.

## ¿Qué versión de NSH necesitan?

NSH cambia rápido, y una biblioteca hecha para una línea de versiones no compila en la siguiente. A 29 de diciembre de
2026, la versión más reciente de NSH es la 0.11.1. nsh-shadcn 0.1.9 y shadcn-nsh 0.33 necesitan la 0.11.1; nsh-ui 0.2
necesita la 0.11.0 o una versión 0.11 posterior. El crate nsh-ui-sdk de crates.io, 0.15.1, todavía pide NSH 0.10. Fija
las versiones y actualiza NSH y la biblioteca a la vez.

## Probar nsh-shadcn

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

O mira primero: [todos los componentes](components/) funcionan en vivo en el navegador. Para hacer algo con ellos, sigue
[Crear una app de escritorio en Rust con shadcn/ui](guides/rust-desktop-app/). Si aún no te has decidido por NSH, lee
[shadcn/ui en Rust: las opciones](blog/shadcn-ui-in-rust/).
