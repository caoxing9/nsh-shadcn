---
title: Crear una app de escritorio en Rust con shadcn/ui
description: De una carpeta vacía a una app nativa para macOS, Windows o Linux en Rust con el aspecto de shadcn/ui: un sidebar, páginas, un diálogo, un tema, una prueba de UI y un paquete.
english: 868b1f5480c1
---

En esta guía harás una app nativa en Rust con los componentes de shadcn/ui, le añadirás una página, probarás esa página
y empaquetarás la app. La app no tiene web view ni JavaScript: [NSH](https://nsh.dev) dibuja los componentes con las
vistas de la propia plataforma.

Necesitas [Rust](https://rustup.rs) y la [CLI de NSH](https://nsh.dev/docs/installation).

## Iniciar la app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Se abre una ventana con un sidebar, una página de tarjetas, una lista de tareas y unos ajustes que cambian el tema. Se
recompila a medida que editas. Las partes que más tocarás:

| Dónde | Qué |
|---|---|
| `src/lib.rs` | La ventana, el sidebar y las páginas que muestra |
| `src/pages/` | Un archivo por página |
| `src/settings.rs` | Modo claro y oscuro y el color del tema, que se conservan entre sesiones |
| `tests/` | Pruebas de UI |

## Añadir una página

La página guarda notas: un botón abre un diálogo y Save añade lo que se ha escrito. Escríbela en `src/pages/notes.rs`:

```rust
use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

pub fn page(notes: Signal<Vec<SharedString>>) -> View {
    let open = signal(false);
    let draft = signal(SharedString::default());
    let save = move || {
        notes.update(|notes| notes.push(draft.get_untracked()));
        draft.set(SharedString::default());
        open.set(false);
        ui::toast("Note saved").show();
    };
    view()
        .app_class("gap-4")
        .child(
            view().app_class("flex-row").child(
                ui::button("New note").icon(Some(IconName::Plus)).on_press(move || open.set(true)),
            ),
        )
        .child(each(notes, |note| note.clone(), |note, _| {
            ui::card().child(ui::card_content().child(text(move || note.get()).app_class("text-sm")))
        }))
        .child(
            ui::dialog()
                .open(move || Some(open.get()))
                .on_open_change(move |now: &bool| open.set(*now))
                .child(
                    ui::dialog_content()
                        .child(ui::dialog_header().child(ui::dialog_title("New note")))
                        .child(
                            ui::textarea()
                                .placeholder(Some("What do you want to remember?".into()))
                                .accessibility_label(Some("Note".into()))
                                .value(move || Some(draft.get()))
                                .on_change(move |value: &SharedString| draft.set(value.clone())),
                        )
                        .child(ui::dialog_footer().child(
                            ui::button("Save").disabled(move || draft.with(|d| d.trim().is_empty())).on_press(save),
                        )),
                ),
        )
}
```

Si conoces shadcn/ui, ya conoces esto: `DialogContent`, `DialogHeader` y `DialogFooter` son `dialog_content()`,
`dialog_header()` y `dialog_footer()`, una prop es un setter y `className` es `.app_class("..")`. El estado vive en
signals; un closure que lee una se actualiza con ella.

Después, indícale a la app que existe. En `src/pages/mod.rs`:

```rust
pub mod notes;
```

En `src/lib.rs`, `Page` recibe una variante más, y el compilador señala cada `match` que necesita una línea para ella:

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

Las notas viven en `App`, junto a las tareas, así que se conservan cuando el usuario cambia de página:

```rust
let notes = signal(Vec::new());
```

## Probarla

Una prueba de UI pulsa y escribe como lo haría un usuario. En `tests/notes.test.tsx`:

```tsx
import { open, test } from "nsh/test";

test("a saved note shows on the page", async () => {
  const ui = await open("..", { width: 1024, height: 720 });
  await ui.press("role:button[Notes]");
  await ui.press("role:button[New note]");
  await ui.type("label:Note", "Buy milk");
  await ui.press("role:button[Save]");
  await ui.waitFor("text:Buy milk");
});
```

`nsh test` la ejecuta sin abrir una ventana. `nsh test --target macos` (o `windows`, `linux`) la ejecuta en las vistas
de la propia plataforma.

## Personalizarla

`ThemeConfig` recibe los colores base, los temas de acento y el radio de shadcn, y cambia todos los componentes a la vez:

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

Un tema exportado del editor de temas de shadcn o de tweakcn funciona tal cual:
`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

Un componente concreto se cambia con clases, que van después de las suyas y por eso tienen prioridad:

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## Empaquetarla

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## Siguientes pasos

- [Todos los componentes](components/), en vivo, con su Rust y su TSX
- [Una app de chat con IA](guides/ai-chat-app/) que muestra en streaming la respuesta de un modelo
- [Las otras formas de tener el aspecto de shadcn/ui en Rust](blog/shadcn-ui-in-rust/) y cuándo elegirlas
