---
title: Eine Desktop-App in Rust mit shadcn/ui bauen
description: Vom leeren Ordner zur nativen App für macOS, Windows oder Linux in Rust, die wie shadcn/ui aussieht: mit Sidebar, Seiten, Dialog, Theme, UI-Test und Paket.
english: 868b1f5480c1
---

In dieser Anleitung bauen Sie eine native App in Rust mit den Komponenten von shadcn/ui, fügen eine Seite hinzu, testen
sie und paketieren die App. Die App enthält weder WebView noch JavaScript: [NSH](https://nsh.dev) zeichnet die
Komponenten mit den Views der jeweiligen Plattform.

Sie brauchen [Rust](https://rustup.rs) und die [NSH CLI](https://nsh.dev/docs/installation).

## Die App starten

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Es öffnet sich ein Fenster mit einer Sidebar, einer Seite mit Karten, einer Aufgabenliste und Einstellungen, die das
Theme ändern. Während Sie den Code bearbeiten, wird die App neu gebaut. Damit arbeiten Sie am häufigsten:

| Wo | Was |
|---|---|
| `src/lib.rs` | Das Fenster, die Sidebar und die Seiten, die sie anzeigt |
| `src/pages/` | Eine Datei pro Seite |
| `src/settings.rs` | Hell und Dunkel, die Farbe des Themes, über Neustarts hinweg gespeichert |
| `tests/` | UI-Tests |

## Eine Seite hinzufügen

Die Seite verwaltet Notizen: Ein Button öffnet einen Dialog, und Save fügt den eingegebenen Text hinzu. Schreiben Sie
sie in `src/pages/notes.rs`:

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

Wenn Sie shadcn/ui kennen, kennen Sie auch das hier: `DialogContent`, `DialogHeader` und `DialogFooter` heißen
`dialog_content()`, `dialog_header()` und `dialog_footer()`, eine Prop ist ein Setter, und `className` ist
`.app_class("..")`. Der State liegt in Signalen; eine Closure, die ein Signal liest, folgt ihm.

Machen Sie die Seite nun in der App bekannt. In `src/pages/mod.rs`:

```rust
pub mod notes;
```

In `src/lib.rs` bekommt `Page` eine Variante, und der Compiler nennt jedes `match`, das dafür eine Zeile braucht:

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

Die Notizen liegen in `App`, neben den Aufgaben, und bleiben deshalb beim Seitenwechsel erhalten:

```rust
let notes = signal(Vec::new());
```

## Testen

Ein UI-Test klickt und tippt wie ein Benutzer. In `tests/notes.test.tsx`:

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

`nsh test` führt ihn aus, ohne ein Fenster zu öffnen. `nsh test --target macos` (oder `windows`, `linux`) führt ihn in
den Views der Plattform aus.

## Das Aussehen anpassen

`ThemeConfig` nimmt die Basisfarben, Akzent-Themes und Radien von shadcn entgegen und ändert alle Komponenten auf einmal:

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

Ein Theme, das Sie aus dem Theme-Editor von shadcn oder aus tweakcn exportieren, funktioniert unverändert:
`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

Eine einzelne Komponente ändern Sie mit Klassen. Sie stehen hinter den eigenen Klassen der Komponente und haben deshalb
Vorrang:

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## Paketieren

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## Wie es weitergeht

- [Alle Komponenten](components/), live ausführbar, mit Rust- und TSX-Code
- [Eine KI-Chat-App](guides/ai-chat-app/), die die Antwort eines Modells streamt
- [Die anderen Wege zum Look von shadcn/ui in Rust](blog/shadcn-ui-in-rust/) und wann welcher passt
