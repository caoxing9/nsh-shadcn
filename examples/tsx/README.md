# nsh-shadcn in a TSX app

A settings screen written in TSX on [NSH](https://nsh.dev), with nsh-shadcn's components: Tabs, Card, Field,
Input, Select, Switch, Separator, Badge, Avatar, a Dialog, a DropdownMenu, sonner's toasts and a light / dark switch.
`App.tsx` is the whole app.

`components/` has a short example of every component, which the [docs](https://caoxing9.github.io/nsh-shadcn/) show;
`nsh run Components.tsx` goes through them.

![The settings screen, light](screenshots/settings-light.png)

```sh
nsh run                                       # a macOS, Linux or Windows window; --target ios, android, web
nsh test tests/settings.test.tsx              # headless (the screenshot tests need a real platform)
nsh test --target macos tests/settings.test.tsx   # in real macOS windows, saving screenshots/settings-{light,dark}.png
```

`nsh.json` takes nsh-shadcn from this checkout (`"nsh-shadcn": { "path": "../.." }`), so the example runs the
components as they are in the repository. nsh-shadcn is Rust: the first `nsh run` builds it (the Rust toolchain must
be installed, [rustup.rs](https://rustup.rs)), later runs reuse the build.

## Start an app from it

NSH 0.10's `nsh init` has its own templates only (`--template ts|rust|mixed`), so start from a fresh app and add
nsh-shadcn:

```sh
nsh init my-app --template ts && cd my-app
nsh add nsh-shadcn          # from crates.io; `nsh add github:caoxing9/nsh-shadcn` for the main branch
curl -fsSLO https://raw.githubusercontent.com/caoxing9/nsh-shadcn/main/examples/tsx/App.tsx && rm App.test.tsx
nsh run
```

Or copy this folder and point its dependency at a published version: `nsh remove nsh-shadcn && nsh add nsh-shadcn`.
(`toast` from TSX and shadcn's dashed values such as `size="icon-sm"` need nsh-shadcn 0.1.2 or later.)

## From React's shadcn/ui to TSX on NSH

The components, props and values are shadcn's (`variant="outline"`, `size="icon-sm"`, `orientation="horizontal"`),
with what NSH does differently:

- **Text goes in a prop, not in children.** NSH shows text only inside a `<Text>`, so a component's own text is a
  prop: `<Button label="Save" />`, `<Badge label="New" />`, `<CardTitle title="…" />`,
  `<CardDescription description="…" />`, `<DialogTitle text="…" />`, `<DialogDescription text="…" />`,
  `<Label text="…" />`, `<FieldLabel label="…" />`, `<FieldDescription label="…" />`, `<TabsTrigger label="…" />`,
  `<DropdownMenuItem label="…" />`. Children are for elements (an icon, a shortcut, a badge).
- **`class`, not `className`**: the app's classes come after the component's and win, as in shadcn.
- **Events carry an object**: `onChange={(e) => name.set(e.value)}` (`Input`), `onCheckedChange={(e) => …e.checked}`
  (`Switch`, `Checkbox`), `onValueChange={(e) => …e.value}` (`Select`, `Tabs`, `RadioGroup`),
  `onOpenChange={(e) => …e.open}`. A button's press is `onPress`; a menu item's `onSelect`.
- **`asChild` triggers are props**: `<Dialog trigger={<Button … />}>`, `<DialogClose button={<Button … />} />`,
  `<DropdownMenu trigger={<DropdownMenuTrigger label="…" />}>`.
- **Select takes its items**: `<Select items={[{ value: "en", title: "English" }]} value={…} onValueChange={…} />`
  in place of `SelectTrigger` / `SelectContent` / `SelectItem` children; a `group` on an item makes the groups.
- **Invalid states are props**: `invalid` on `Input` and `Field` (shadcn's `aria-invalid` and `data-invalid`).
- **A partly checked box is a prop**: `<Checkbox checked={all()} indeterminate={some() && !all()} />`, not
  `checked="indeterminate"`.
- **Validation is a function**: `validate(value, { required: "…", minLength: { length: 8, message: "…" } })` gives
  `FieldError`'s `errors`, in place of react-hook-form's `FormMessage`.
- **Toasts are sonner's**: put one `<Toaster />` in the app, then `toast("…", { description, action })`,
  `toast.success(..)`, `toast.error(..)`, `toast.dismiss(id)`.
- **The root sets the body's colors**: shadcn's `globals.css` gives `body` `bg-background text-foreground`; on NSH,
  give them to the app's root view, or an outline or ghost button's label stays the default text color in dark mode.
- **A component that draws nothing still has its view**: an empty `FieldError` takes a gap in its `Field`; mount it
  with `<If when={…}>` instead.
- **Dark mode** is NSH's appearance: `setColorScheme("dark" | "light" | "system")` and `colorScheme()` from `"nsh"`.

Every component and prop is typed: `nsh check` (or the editor, after a first `nsh check`) reads
`.nsh/types/nsh-shadcn.d.ts`, generated from the crate's Rust doc comments.
