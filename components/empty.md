# Empty

> Use the Empty component to display an empty state. shadcn/ui's Empty for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/empty/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/empty.rs · shadcn/ui: https://ui.shadcn.com/docs/components/empty · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn empty() -> View {
    view()
        .app_class(cls("flex flex-row gap-6"))
        .child(
            ui::empty()
                .child(
                    ui::empty_header()
                        .child(
                            ui::empty_media()
                                .variant(ui::EmptyMediaVariant::Icon)
                                .icon(Some(IconName::FolderCode)),
                        )
                        .child(ui::empty_title("No Projects Yet"))
                        .child(ui::empty_description(
                            "You haven't created any projects yet. Get started by creating your first project.",
                        )),
                )
                .child(
                    ui::empty_content().child(
                        view()
                            .app_class(cls("flex flex-row gap-2"))
                            .child(ui::button("Create Project"))
                            .child(ui::button("Import Project").outline()),
                    ),
                )
                .child(
                    ui::button("Learn More")
                        .link()
                        .sm()
                        .app_class(cls("text-muted-foreground px-2.5"))
                        .child(ui::icon(IconName::ArrowUpRight)),
                ),
        )
        .child(
            ui::empty()
                .app_class(cls("border border-dashed border-border"))
                .child(
                    ui::empty_header()
                        .child(
                            ui::empty_media()
                                .variant(ui::EmptyMediaVariant::Icon)
                                .icon(Some(IconName::Cloud)),
                        )
                        .child(ui::empty_title("Cloud Storage Empty"))
                        .child(ui::empty_description(
                            "Upload files to your cloud storage to access them anywhere.",
                        )),
                )
                .child(ui::empty_content().child(ui::button("Upload Files").outline().sm())),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// An empty state: `empty().child(empty_header()..).child(empty_content()..)`.
pub fn empty() -> EmptyElement;
/// An empty state's media, title and description.
pub fn empty_header() -> EmptyHeaderElement;
/// An empty state's picture: `empty_media().icon(Some(IconName::Inbox))`, on a tile with `.variant(EmptyMediaVariant::Icon)`.
pub fn empty_media() -> EmptyMediaElement;
/// An empty state's title.
pub fn empty_title(title: impl Into<SharedString>) -> EmptyTitleElement;
/// An empty state's description.
pub fn empty_description(description: impl Into<SharedString>) -> EmptyDescriptionElement;
/// An empty state's actions, under its header.
pub fn empty_content() -> EmptyContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Button, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "nsh-shadcn";

export function EmptyExample() {
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon" icon="folder-code" />
        <EmptyTitle title="No Projects Yet" />
        <EmptyDescription description="Get started by creating your first project." />
      </EmptyHeader>
      <EmptyContent>
        <Button label="Create Project" />
      </EmptyContent>
    </Empty>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Empty

shadcn's Empty: a centered column saying there is nothing here yet, and what to do about it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### EmptyHeader

shadcn's EmptyHeader: the media, title and description.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### EmptyMedia

shadcn's EmptyMedia: the picture above the title.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "icon"` | `EmptyMediaVariant` | `"default"` | `default` or `icon` (a tile). |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon: 24 points on the `icon` tile. |
| `children` | `JSX.Element` | `.child(..)` |  | Other media: an avatar, an image. |

### EmptyTitle

shadcn's EmptyTitle.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `title` | `string \| null` | `Option<SharedString>` |  | The title. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the title. |

### EmptyDescription

shadcn's EmptyDescription: muted text under the title.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `description` | `string \| null` | `Option<SharedString>` |  | The description. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the description (a link). |

### EmptyContent

shadcn's EmptyContent: the actions under the header.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

## Where it differs from shadcn/ui in the browser

- `EmptyMedia`'s `[&_svg]:pointer-events-none [&_svg]:shrink-0` and the icon variant's `[&_svg:not([class*='size-'])]:size-6` size an icon in it; NSH has no descendant selectors, so the `icon` prop's icon takes them.
- `EmptyDescription`'s `[&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary` style a link in it; a link there takes them as the app's classes.
- `Empty` adds `text-base`: text in it with no size of its own inherits the page's 16px / 1.5 in shadcn; NSH's default text is 14 points.
- `text-balance` lays lines out as NSH wraps any text: NSH has no balanced wrapping, so a description breaks where it fills its line.
- An `Empty` with a border (shadcn's examples add `border border-dashed`) names its color too: `border border-dashed border-border`.
