---
title: shadcn/ui로 Rust 데스크톱 앱 만들기
description: 빈 폴더에서 시작해 shadcn/ui 모양의 macOS, Windows, Linux용 네이티브 앱을 Rust로 만듭니다. 사이드바, 페이지, 다이얼로그, 테마, UI 테스트, 패키징까지 다룹니다.
english: 868b1f5480c1
---

이 가이드에서는 shadcn/ui 컴포넌트로 네이티브 Rust 앱을 만들고, 페이지를 추가하고, 그 페이지를 테스트한 다음 앱을 패키징합니다. 앱에는 웹 뷰도 JavaScript도 없습니다. [NSH](https://nsh.dev)가 플랫폼의 자체 뷰로 컴포넌트를 그립니다.

[Rust](https://rustup.rs)와 [NSH CLI](https://nsh.dev/docs/installation)가 필요합니다.

## 앱 시작하기

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

사이드바, 카드가 있는 페이지, 작업 목록, 테마를 바꾸는 설정이 있는 창이 열립니다. 코드를 수정하면 앱이 다시 빌드됩니다. 가장 자주 손대는 부분은 다음과 같습니다.

| 위치 | 내용 |
|---|---|
| `src/lib.rs` | 창, 사이드바, 사이드바에서 여는 페이지 |
| `src/pages/` | 페이지마다 파일 하나 |
| `src/settings.rs` | 라이트와 다크, 테마 색상. 앱을 다시 실행해도 유지됩니다 |
| `tests/` | UI 테스트 |

## 페이지 추가하기

메모를 보관하는 페이지입니다. 버튼을 누르면 다이얼로그가 열리고, Save를 누르면 입력한 내용이 추가됩니다. `src/pages/notes.rs`에 다음과 같이 작성하세요.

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

shadcn/ui를 안다면 이미 익숙한 코드입니다. `DialogContent`, `DialogHeader`, `DialogFooter`는 `dialog_content()`, `dialog_header()`, `dialog_footer()`가 되고, prop은 setter가 되며, `className`은 `.app_class("..")`가 됩니다. 상태는 시그널에 담기고, 시그널을 읽는 클로저는 그 변화를 따라갑니다.

이제 앱에 이 페이지를 등록합니다. `src/pages/mod.rs`에 다음을 추가하세요.

```rust
pub mod notes;
```

`src/lib.rs`에서는 `Page`에 variant를 하나 추가합니다. 그러면 새 줄이 필요한 `match`를 컴파일러가 모두 알려 줍니다.

```rust
enum Page { Home, Tasks, Notes, Settings }

const ALL: [Page; 4] = [Page::Home, Page::Tasks, Page::Notes, Page::Settings];

Page::Notes => "Notes",
Page::Notes => IconName::File,
Page::Notes => pages::notes::page(notes).into_element(),
```

메모는 작업 목록과 함께 `App`에 두므로 페이지를 옮겨도 그대로 남아 있습니다.

```rust
let notes = signal(Vec::new());
```

## 테스트하기

UI 테스트는 사용자처럼 누르고 입력합니다. `tests/notes.test.tsx`에 작성하세요.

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

`nsh test`는 창을 열지 않고 테스트를 실행합니다. `nsh test --target macos`(또는 `windows`, `linux`)는 플랫폼의 자체 뷰에서 실행합니다.

## 원하는 모양으로 바꾸기

`ThemeConfig`는 shadcn의 기본 색상, 강조 테마, radius를 받아 모든 컴포넌트를 한 번에 바꿉니다.

```rust
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

ThemeConfig::new(BaseColor::Zinc).color(ThemeColor::Blue).radius(Radius::Large).apply();
```

shadcn의 테마 편집기나 tweakcn에서 내보낸 테마도 그대로 쓸 수 있습니다: `nsh_shadcn::theme::apply_css(include_str!("theme.css"))`.

컴포넌트 하나만 바꿀 때는 클래스를 씁니다. 추가한 클래스는 컴포넌트의 클래스 뒤에 오므로 우선 적용됩니다.

```rust
ui::button("Upgrade").app_class("rounded-full bg-blue-600 px-6 hover:bg-blue-700")
```

## 패키징하기

```sh
nsh package --target macos   # or windows, linux, web, ios, android
```

## 다음 단계

- [모든 컴포넌트](components/): 바로 실행해 볼 수 있고 Rust와 TSX 코드도 함께 있습니다
- [AI 채팅 앱](guides/ai-chat-app/): 모델의 답변을 스트리밍합니다
- [Rust에서 shadcn/ui의 모양을 내는 다른 방법](blog/shadcn-ui-in-rust/)과 각각을 선택할 때
