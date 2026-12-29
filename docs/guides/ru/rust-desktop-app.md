---
title: Десктопное приложение на Rust с shadcn/ui
description: От пустой папки до нативного приложения на Rust для macOS, Windows или Linux, которое выглядит как shadcn/ui: боковая панель, страницы, диалог, тема, UI-тест и пакет.
english: 868b1f5480c1
---

В этом руководстве вы создадите нативное приложение на Rust с компонентами shadcn/ui, добавите в него страницу,
протестируете её и соберёте пакет. В приложении нет ни WebView, ни JavaScript: [NSH](https://nsh.dev) рисует компоненты
нативными элементами самой платформы.

Понадобятся [Rust](https://rustup.rs) и [NSH CLI](https://nsh.dev/docs/installation).

## Запустите приложение

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Откроется окно с боковой панелью, страницей с карточками, списком задач и настройками, которые меняют тему. Приложение
пересобирается по мере того, как вы правите код. Чаще всего вы будете менять:

| Где | Что |
|---|---|
| `src/lib.rs` | Окно, боковая панель и страницы, которые оно показывает |
| `src/pages/` | По файлу на страницу |
| `src/settings.rs` | Светлая и тёмная тема, цвет темы; сохраняются между запусками |
| `tests/` | UI-тесты |

## Добавьте страницу

На странице хранятся заметки: кнопка открывает диалог, а Save добавляет введённый текст. Создайте её в файле
`src/pages/notes.rs`:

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

Если вы знаете shadcn/ui, всё это вам знакомо: `DialogContent`, `DialogHeader` и `DialogFooter` — это `dialog_content()`,
`dialog_header()` и `dialog_footer()`, проп — это сеттер, а `className` — это `.app_class("..")`. Состояние хранится в
сигналах; замыкание, которое читает сигнал, следит за его изменениями.

Теперь подключите страницу к приложению. В `src/pages/mod.rs`:

```rust
pub mod notes;
```

В `src/lib.rs` у `Page` появляется новый вариант, и компилятор укажет каждый `match`, в который нужно добавить строку:

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

Заметки хранятся в `App` рядом с задачами, поэтому не пропадают при переходе на другую страницу:

```rust
let notes = signal(Vec::new());
```

## Протестируйте её

UI-тест нажимает кнопки и вводит текст так же, как пользователь. В `tests/notes.test.tsx`:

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

`nsh test` запускает его, не открывая окна. `nsh test --target macos` (или `windows`, `linux`) запускает его с нативными
элементами платформы.

## Настройте вид

`ThemeConfig` принимает базовые цвета, акцентные темы и радиус из shadcn и меняет сразу все компоненты:

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

Тема, экспортированная из редактора тем shadcn или tweakcn, работает как есть:
`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

Отдельный компонент меняется классами: они идут после его собственных и поэтому имеют приоритет:

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## Соберите пакет

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## Что дальше

- [Все компоненты](components/), запущенные прямо на странице, с кодом на Rust и TSX
- [Приложение для чата с ИИ](guides/ai-chat-app/) с потоковым выводом ответа модели
- [Другие способы получить вид shadcn/ui в Rust](blog/shadcn-ui-in-rust/) и когда их выбирать
