---
title: Créer une application de bureau Rust avec shadcn/ui
description: D’un dossier vide à une application native macOS, Windows ou Linux en Rust, au style de shadcn/ui : une barre latérale, des pages, une boîte de dialogue, un thème, un test d’interface et un paquet.
english: 868b1f5480c1
---

Dans ce guide, vous créez une application native en Rust avec les composants de shadcn/ui, vous y ajoutez une page, vous
testez cette page et vous empaquetez l’application. Elle ne contient ni web view ni JavaScript : [NSH](https://nsh.dev)
dessine les composants avec les vues de la plateforme.

Il vous faut [Rust](https://rustup.rs) et la [CLI de NSH](https://nsh.dev/docs/installation).

## Démarrer l’application

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Une fenêtre s’ouvre avec une barre latérale, une page de cartes, une liste de tâches et des réglages qui changent le
thème. L’application se recompile au fil de vos modifications. Voici les parties que vous toucherez le plus :

| Où | Quoi |
|---|---|
| `src/lib.rs` | La fenêtre, la barre latérale et les pages affichées |
| `src/pages/` | Un fichier par page |
| `src/settings.rs` | Les modes clair et sombre et la couleur du thème, conservés d’un lancement à l’autre |
| `tests/` | Les tests d’interface |

## Ajouter une page

La page garde des notes : un bouton ouvre une boîte de dialogue, et Save ajoute le texte saisi. Écrivez-la dans
`src/pages/notes.rs` :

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

Si vous connaissez shadcn/ui, vous êtes en terrain connu : `DialogContent`, `DialogHeader` et `DialogFooter` deviennent
`dialog_content()`, `dialog_header()` et `dialog_footer()`, une prop est un setter, et `className` devient
`.app_class("..")`. L’état vit dans des signaux ; une closure qui en lit un le suit.

Déclarez ensuite la page dans l’application. Dans `src/pages/mod.rs` :

```rust
pub mod notes;
```

Dans `src/lib.rs`, `Page` reçoit une variante, et le compilateur signale chaque `match` auquel il faut ajouter une ligne :

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

Les notes vivent dans `App`, à côté des tâches, et restent donc là quand l’utilisateur change de page :

```rust
let notes = signal(Vec::new());
```

## La tester

Un test d’interface clique et saisit du texte comme un utilisateur. Dans `tests/notes.test.tsx` :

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

`nsh test` l’exécute sans ouvrir de fenêtre. `nsh test --target macos` (ou `windows`, `linux`) l’exécute dans les vues
de la plateforme.

## Personnaliser l’application

`ThemeConfig` prend les couleurs de base, les thèmes d’accent et le rayon de shadcn, et change tous les composants d’un
coup :

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

Un thème exporté depuis l’éditeur de thèmes de shadcn ou depuis tweakcn fonctionne tel quel :
`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

Pour modifier un seul composant, passez-lui des classes, qui viennent après les siennes et l’emportent donc :

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## L’empaqueter

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## Et ensuite

- [Tous les composants](components/), exécutés en direct, avec leur code Rust et TSX
- [Une application de chat IA](guides/ai-chat-app/) qui affiche la réponse d’un modèle en streaming
- [Les autres façons d’obtenir le style de shadcn/ui en Rust](blog/shadcn-ui-in-rust/), et quand les choisir
