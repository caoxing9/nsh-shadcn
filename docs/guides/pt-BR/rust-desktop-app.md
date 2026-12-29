---
title: Crie um app desktop em Rust com shadcn/ui
description: De uma pasta vazia a um app nativo em Rust para macOS, Windows ou Linux com o visual do shadcn/ui: uma sidebar, páginas, um diálogo, um tema, um teste de UI e um pacote.
english: 868b1f5480c1
---

Neste guia, você cria um app nativo em Rust com os componentes do shadcn/ui, adiciona uma página, testa essa página e
empacota o app. Não há web view nem JavaScript no app: o [NSH](https://nsh.dev) desenha os componentes com as views da
própria plataforma.

Você precisa do [Rust](https://rustup.rs) e da [CLI do NSH](https://nsh.dev/docs/installation).

## Inicie o app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Uma janela se abre com uma sidebar, uma página de cards, uma lista de tarefas e configurações que mudam o tema. O app é
recompilado enquanto você edita. Estas são as partes em que você mais vai mexer:

| Onde | O quê |
|---|---|
| `src/lib.rs` | A janela, a sidebar e as páginas que ela mostra |
| `src/pages/` | Um arquivo por página |
| `src/settings.rs` | Claro e escuro, a cor do tema, salvos entre uma execução e outra |
| `tests/` | Testes de UI |

## Adicione uma página

A página guarda notas: um botão abre um diálogo, e Save adiciona o que foi digitado. Escreva-a em `src/pages/notes.rs`:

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

Se você conhece o shadcn/ui, já conhece isto: `DialogContent`, `DialogHeader` e `DialogFooter` são `dialog_content()`,
`dialog_header()` e `dialog_footer()`, uma prop é um setter e `className` é `.app_class("..")`. O estado fica em
signals; uma closure que lê um signal acompanha as mudanças dele.

Depois, informe a página ao app. Em `src/pages/mod.rs`:

```rust
pub mod notes;
```

Em `src/lib.rs`, `Page` ganha uma variante, e o compilador aponta cada `match` que precisa de uma linha para ela:

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

As notas ficam em `App`, ao lado das tarefas, e por isso continuam lá quando o usuário muda de página:

```rust
let notes = signal(Vec::new());
```

## Teste a página

Um teste de UI clica e digita como um usuário. Em `tests/notes.test.tsx`:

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

`nsh test` roda o teste sem abrir uma janela. `nsh test --target macos` (ou `windows`, `linux`) roda o teste nas views da
própria plataforma.

## Deixe com a sua cara

`ThemeConfig` recebe as cores de base, os temas de destaque e o raio do shadcn, e muda todos os componentes de uma vez:

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

Um tema exportado do editor de temas do shadcn ou do tweakcn funciona sem alterações:
`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

Para mudar um só componente, use classes: elas vêm depois das classes dele e, por isso, prevalecem:

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## Empacote o app

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## Próximos passos

- [Todos os componentes](components/), rodando ao vivo, com o código em Rust e TSX
- [Um app de chat com IA](guides/ai-chat-app/) que mostra a resposta de um modelo em streaming
- [As outras formas de ter o visual do shadcn/ui em Rust](blog/shadcn-ui-in-rust/) e quando escolher cada uma
