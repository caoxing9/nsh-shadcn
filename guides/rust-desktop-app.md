# Build a Rust desktop app with shadcn/ui

From an empty folder to a native macOS, Windows or Linux app in Rust that looks like shadcn/ui: a sidebar, pages, a dialog, a theme, a UI test and a package.

This guide makes a native app in Rust with shadcn/ui's components, adds a page to it, tests the page and packages the
app. There is no web view and no JavaScript in the app: [NSH](https://nsh.dev) draws the components with the
platform's own views.

You need [Rust](https://rustup.rs) and the [NSH CLI](https://nsh.dev/docs/installation).

## Start the app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

A window opens with a sidebar, a page of cards, a list of tasks and settings that change the theme. It rebuilds as you
edit. The parts you touch most:

| Where | What |
|---|---|
| `src/lib.rs` | The window, the sidebar and the pages it shows |
| `src/pages/` | A file per page |
| `src/settings.rs` | Light and dark, the theme's color, saved across launches |
| `tests/` | UI tests |

## Add a page

The page keeps notes: a button opens a dialog, and Save adds what was typed. Write it in `src/pages/notes.rs`:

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

If you know shadcn/ui, you know this: `DialogContent`, `DialogHeader` and `DialogFooter` are `dialog_content()`,
`dialog_header()` and `dialog_footer()`, a prop is a setter, and `className` is `.app_class("..")`. State lives in
signals; a closure that reads one follows it.

Then tell the app about it. In `src/pages/mod.rs`:

```rust
pub mod notes;
```

In `src/lib.rs`, `Page` gets a variant, and the compiler names each `match` that needs a line for it:

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

The notes live in `App`, next to the tasks, so they stay when the user changes page:

```rust
let notes = signal(Vec::new());
```

## Test it

A UI test presses and types as a user does. In `tests/notes.test.tsx`:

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

`nsh test` runs it without opening a window. `nsh test --target macos` (or `windows`, `linux`) runs it in the
platform's own views.

## Make it yours

`ThemeConfig` takes shadcn's base colors, accent themes and radius, and changes every component at once:

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

A theme exported from shadcn's theme editor or tweakcn works as it is:
`nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

One component changes with classes, which come after its own and so win:

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## Package it

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## Next

- [Every component](https://caoxing9.github.io/nsh-shadcn/components/), running live, with its Rust and TSX
- [An AI chat app](https://caoxing9.github.io/nsh-shadcn/guides/ai-chat-app.md) that streams a model's reply
- [The other ways to have shadcn/ui's look in Rust](https://caoxing9.github.io/nsh-shadcn/guides/shadcn-ui-in-rust.md), and when to choose them
