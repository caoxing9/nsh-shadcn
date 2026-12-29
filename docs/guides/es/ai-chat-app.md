---
title: Crear una app nativa de chat con IA
description: Un cliente de chat para escritorio y móvil con los componentes de chat de shadcn/ui: respuestas en streaming como Markdown, razonamiento, llamadas a herramientas, preguntas al usuario y cualquier servidor con la API de chat de OpenAI.
english: 9caada6e1fc4
---

Esta guía parte de una app de chat que ya funciona y muestra dónde cambiarla: el modelo con el que habla, las
herramientas que el modelo puede llamar y cómo se dibuja una respuesta. La app está en TSX sobre
[NSH](https://nsh.dev); sus componentes son vistas nativas de un crate de Rust.

Necesitas [Rust](https://rustup.rs) y la [CLI de NSH](https://nsh.dev/docs/installation).

## Iniciar la app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

Responde con un modelo de demostración que no necesita red, así que puedes probarlo todo desde el principio: una
respuesta en streaming, el razonamiento del modelo, una llamada a una herramienta y una pregunta que te hace.

## Conectar un modelo

Abre los ajustes de la app y elige un servidor con la API de chat de OpenAI. Para [Ollama](https://ollama.com) en la
misma máquina, la dirección es `http://localhost:11434/v1`. La clave solo se guarda en memoria: desaparece al cerrar la
app. Si quieres conservarla, guárdala donde tu plataforma guarda los secretos, no en los ajustes de la app.

Un modelo es un objeto cuyo `reply` produce fragmentos de texto, razonamiento y llamadas a herramientas. Para un modelo
con otra API, añade en `model/` un archivo que cumpla con `Model`, de `model/types.ts`:

```tsx
{{ templates/chat/model/types.ts }}
```

## Dar una herramienta al modelo

`model/tools.ts` contiene lo que el modelo puede llamar: la descripción de cada herramienta, sus parámetros como JSON
Schema y la función que la ejecuta. La app tiene dos, `current_time` y `ask_user`. La segunda no ejecuta nada: la app
dibuja sus preguntas con [Questionnaire](components/questionnaire/) y devuelve al modelo las respuestas del usuario.

Una herramienta que modifica algo, como un archivo, debería preguntar antes al usuario. El texto que lee un modelo puede
inducirlo a hacer una llamada.

## Dibujar la respuesta

Una respuesta es una lista de partes, y cada una tiene su componente:

| Parte | Componente |
|---|---|
| Texto | [Markdown](components/markdown/): `streaming` mientras se escribe |
| Razonamiento y llamadas a herramientas | [Trace](components/trace/): una línea que se despliega |
| Una pregunta | [Questionnaire](components/questionnaire/) |
| Código en el texto | El aspecto de [Code Block](components/code-block/), dentro de Markdown |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

Un enlace en una respuesta es texto del modelo, no tuyo: la app solo abre direcciones `http` y `https`.

La lista en sí es un [Message Scroller](components/message-scroller/): sigue la respuesta a medida que crece y deja de
seguirla cuando el lector se desplaza hacia arriba.

## Probarla

`tests/app.test.tsx` ejecuta la app completa con el modelo de demostración: una respuesta en streaming, Stop, una
pregunta contestada y una conversación eliminada. `nsh test` no necesita red ni clave.

## En Rust

Los componentes son los mismos desde Rust (`ui::markdown(..)`, `ui::trace()`, `ui::use_questionnaire()`). La app está en
TSX por una sola razón: en NSH 0.11, `fetch` en Rust entrega el cuerpo completo, y solo en TSX entrega la respuesta por
partes. Una app en Rust puede hacer streaming con su propio cliente HTTP.

## Siguientes pasos

- [Todos los componentes](components/), en vivo
- [Una app de escritorio en Rust](guides/rust-desktop-app/)
