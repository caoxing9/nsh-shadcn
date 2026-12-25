# Sonner

> An opinionated toast component for React. shadcn/ui's Sonner for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/sonner/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/sonner.rs · shadcn/ui: https://ui.shadcn.com/docs/components/sonner · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn sonner() -> View {
    let outline = |name: &'static str| ui::button(name).outline();
    centered()
        .child(ui::toaster())
        .child(outline("Show Toast").on_press(|| {
            ui::toast("Event has been created")
                .description("Sunday, December 03, 2023 at 9:00 AM")
                .action("Undo", || {})
                .show();
        }))
        .child(
            view()
                .app_class(cls("flex flex-row flex-wrap justify-center gap-2"))
                .child(outline("Default").on_press(|| {
                    ui::toast("Event has been created").show();
                }))
                .child(outline("Success").on_press(|| {
                    ui::toast("Event has been created").success().show();
                }))
                .child(outline("Info").on_press(|| {
                    ui::toast("Be at the area 10 minutes before the event time").info().show();
                }))
                .child(outline("Warning").on_press(|| {
                    ui::toast("Event start time cannot be earlier than 8am").warning().show();
                }))
                .child(outline("Error").on_press(|| {
                    ui::toast("Event has not been created").error().show();
                }))
                .child(outline("Promise").on_press(|| {
                    let id = ui::toast("Loading...").loading().show();
                    // The timer runs on its own: dropping its handle does
                    // not cancel it.
                    drop(set_timeout(Duration::from_secs(2), move || {
                        ui::toast("Event has been created").success().id(id).show();
                    }));
                })),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Where the page's toasts show (sonner's `<Toaster />`); `toast` shows one.
pub fn toaster() -> ToasterElement;
```

Also in Rust:

```rust
/// A toast titled `title`, shown by `SonnerToast::show` in the page's `Toaster`.
pub fn toast(title: impl Into<SharedString>) -> SonnerToast;
/// Dismisses the toast `id`: it runs its exit and goes.
pub fn dismiss(id: ToastId);
/// Dismisses every toast.
pub fn dismiss_all();
impl SonnerToast {
    /// Text under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self;
    /// A button at its end: pressing it runs `on_press` and dismisses the toast.
    pub fn action(mut self, label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self;
    /// Its kind (and icon).
    pub fn kind(mut self, kind: ToastType) -> Self;
    /// `toast.success(..)`.
    pub fn success(self) -> Self;
    /// `toast.info(..)`.
    pub fn info(self) -> Self;
    /// `toast.warning(..)`.
    pub fn warning(self) -> Self;
    /// `toast.error(..)`.
    pub fn error(self) -> Self;
    /// `toast.loading(..)`: it stays until it is replaced or dismissed.
    pub fn loading(self) -> Self;
    /// How long it shows (default 4 seconds); `None`: until dismissed.
    pub fn duration(mut self, duration: Option<Duration>) -> Self;
    /// Replaces the toast `id` where it is (sonner's `id` option): a loading toast becoming its result.
    pub fn id(mut self, id: ToastId) -> Self;
    /// Shows it; its id.
    pub fn show(self) -> ToastId;
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Button, Toaster, toast } from "nsh-shadcn";

export function SonnerExample() {
  return (
    <View class="flex-1 flex-row items-start gap-2">
      <Button
        label="Show Toast"
        variant="outline"
        onPress={() =>
          toast("Event has been created", {
            description: "Sunday, December 03, 2023 at 9:00 AM",
            action: { label: "Undo", onClick: () => toast.info("Undone") },
          })
        }
      />
      <Button label="Error" variant="outline" onPress={() => toast.error("Event has not been created")} />
      {/* Once per app, in its root. */}
      <Toaster position="bottom-right" />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Toaster

shadcn's Toaster: where the page's toasts show. Put one in the page; `toast` shows a toast in it from anywhere.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `position` | `"top-left" \| "top-center" \| "top-right" \| "bottom-left" \| "bottom-center" \| "bottom-right"` | `ToasterPosition` | `"bottom-right"` | Where the toasts show (default `bottom-right`). |
| `visibleToasts` | `number` | `u32` | `3` | How many show at once, collapsed (default 3). |

## Where it differs from shadcn/ui in the browser

- the toast: `padding: 16px`, `background: var(--normal-bg)`, `border: 1px solid var(--normal-border)`, `color: var(--normal-text)`, `border-radius: var(--border-radius)`, `box-shadow: 0 4px 12px rgba(0,0,0,.1)`, `width: 356px`, `font-size: 13px`, a row centered with `gap: 6px`;
- `[data-icon]`: 16 points, `margin: 0 4px 0 -3px`, its SVG `-1px`;
- `[data-content]`: a column, `gap: 2px`; `[data-title]` 500 on a 1.5 line; `[data-description]` 400 on a 1.4 line in `#3f3f3f` (`hsl(0 0% 91%)` in the dark theme);
- `[data-button]`: 24 points tall, `padding: 0 8px`, `border-radius: 4px`, 12 points, 500, the toast's text color as its background and its background as its text, at the end of the row (`margin-left: auto`);
- the toaster: fixed 24 points from its corner (16 below 600 points), 356 wide.
