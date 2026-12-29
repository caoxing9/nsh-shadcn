# nsh-shadcn design

shadcn/ui for NSH (Native Shell), in Rust: every component of shadcn's
`new-york-v4` registry with the same props, variants, sizes and look. One
crate, an nshm: Rust apps call the components, TSX apps import them
(`#[native_module("nsh-shadcn")]`). `nsh-base` owns behavior (focus,
keyboard, popups, accessibility); this crate owns the presentation.

## The rule: shadcn's classes, word for word

A component draws with the Tailwind class strings of its shadcn source
(`apps/v4/registry/new-york-v4/ui/<name>.tsx`), applied with `.app_class(..)`.
The components shadcn has added since new-york-v4 stopped growing (Trace, Code
Block, Questionnaire) are only in `apps/v4/registry/bases/radix/ui/<name>.tsx`,
whose `cn-*` classes a style fills in: they take the ones of Vega
(`apps/v4/registry/styles/style-vega.css`), which is new-york-v4's look.
NSH parses Tailwind 4 natively and its default theme is shadcn's neutral
tokens, so the same strings give the same look, and a shadcn update is a diff
of strings. Typed style methods are used only where a class cannot say it.

Where NSH has no equivalent, the class string changes, and the component's
module doc lists each change. The known ones:

| shadcn | NSH | Why |
|---|---|---|
| `border` (color from the global `* { @apply border-border }`) | `border border-border` | NSH has no global rules |
| `[&_svg]:…`, `has-[>svg]:…`, other descendant selectors | a prop of the component (`icon`, …) | no descendant selectors |
| `data-[state=open]:…` | `aria-expanded:…` / `data-<name>:` | NSH has the boolean data form only |
| `aria-invalid:…` | an `invalid` prop | NSH has no such state |
| `peer-*`, `before:`, `after:` | an element of the component | not supported |
| `animate-in fade-in-0 zoom-in-95` (tw-animate-css) | NSH's popup transitions | no keyframe utilities |

What the port taught, true of every component:

- **Inherited text size.** NSH's default text is 14 points; a browser body is 16px with a 1.5 line height, which
  shadcn text without a size class inherits. A component whose text relies on that inheritance sets `text-base`.
- **Flex items don't shrink.** NSH (like Yoga) defaults `flex-shrink` to 0; text in a row that must wrap or truncate
  gets `shrink` / `min-w-0`. A `flex-1` item adds no width to a `w-fit` parent: use `flex-auto` there.
- **No `calc()`, viewport units or arbitrary property lists.** `calc(...)` lengths become the fixed lengths they
  compute to, `vh` becomes `%`, `transition-[color,box-shadow]` becomes `transition` (colors, opacity, shadows —
  the focus ring is a shadow — and transforms).
- **No child or sibling selectors.** `has-*`, `group-has-*`, `*:`, `[&_…]`, `peer-*` become props, or a context the
  parent provides and its parts read (a part registering itself with a counter when the parent must know it is there).
- **Radix states** become NSH's: `data-[state=open]` → `aria-expanded:` (or the component's open state),
  `data-[state=checked|on]` → `checked:` / `aria-pressed:`, `data-[highlighted]` → `focus:`, `data-[disabled]` →
  `disabled:`, `data-[state=active]` → `selected:`. Boolean `data-<name>:` and `group-data-<name>/<group>:` work.
- **Variant order differs:** NSH sorts breakpoints (`sm:`, `md:`) after `group-*` / `data-*` variants.
- **nsh-base trigger slots wrap their content.** The wrapper gets the press, focus and `aria-expanded`: a Button in
  a trigger slot takes the press itself (nothing opens), and state variants on the slot content never fire. Triggers
  are plain views drawn with Button's classes; open-state looks come from the component's open state.
- **Enter/exit animations** (tw-animate-css `animate-in …`) are NSH's popup, modal and sheet transitions: popups use
  `opacity-0 scale-95` plus an 8-point slide from the side, over 150 ms.
- **Reference pages resolve class conflicts as tailwind-merge does.** A browser applies conflicting classes by CSS
  order, not by position, so `tools/reference/<id>.html` writes the merged class list.

Every component has a unit test that parses all its class strings with NSH's
own parser (`nsh_core::tailwind::parse`, on the default theme) and fails on
any class NSH does not know: an unknown class would otherwise be dropped at
run time with a log line.

## Reasons behind the code

The code has no comments. These are the choices a name cannot explain; do not undo them without reading why.

- **A dialog is centered by a flex box** (`CENTER` in `overlays/dialog.rs`), not shadcn's `translate-[-50%]`: NSH's
  translate moves what is drawn, not the box that takes presses, so the lower half of a tall dialog could not be pressed.
- **A part tells its parent about itself through `report`** (`src/report.rs`), an untracked write in an effect: NSH's
  debug builds warn about a write in a component's body, untracked or not, in every app that has the part.
- **A tooltip is on the trigger's wrapper**: a slot's holder hands listeners and props to the app's element, but not a
  tooltip.
- **The week row of a calendar has no `flex`**: a `display` of ours would show the sixth week `nsh_base` hides.
- **Resizable panels take their percentages as flex bases**: when each has one, `nsh_base` grows them in proportion.
- **An alert dialog sets its state with `try_set`**: the page around an open dialog can go before the dialog does.
- **A toast from JS is shown in a task of the core**: a JS call runs outside the reactive runtime. Its id returns at once.
- **Toasts advance only while they are mounted**, and pause while the stack is expanded.
- **A message scroller with `auto_scroll` stops holding the anchored turn once the reply fills the viewport**, and
  follows the end instead, as shadcn's hand-off does.
- **A panic in a cleanup ends a web app**, where natively it is only logged: `overlays/open.rs` tests that a page with an
  open modal can go. The test waits until the modal was seen, not for a time, which a slow machine outlasts.
- **A questionnaire moves the focus to another radio by way of none** (`move_focus`): in a radio group only the stop of
  Tab takes the focus, and that is the focused radio until the focus has left it.
- **A questionnaire's error is there and `hidden`** while there is none: the empty place of a `when` takes a `gap`.
- **A chart's band cursor is behind the bars and its line cursor over them**, as recharts draws them.
- **Spinners and skeletons move in screenshots**: NSH on macOS animates them under reduced motion too, so they differ
  from the reference from run to run.
- **Gallery and example roots set `text-base`**, a browser page's body text.
- **On a touch screen shadcn's sizes stay and the area that takes the finger grows** (`src/touch.rs`): 10 points around
  a checkbox, radio or switch, less than the 12 between two of them, so neither takes a press on the other; 14 around a
  dialog's close button. A mouse gets no larger area. Buttons keep shadcn's heights (24 to 40 points, where Apple asks
  for 44): an app for phones picks `lg`.
- **`touch::menu_is_sheet` repeats nsh-base's private rule** for when a menu is a sheet, as nsh-base has no way to ask;
  a list (Select, Combobox) is one on every touch screen. Check both when NSH moves.
- **Safe areas are padding on the panel and a margin on its close button**: NSH reads `env()` in paddings and margins
  only, and an absolute child is placed from the panel's edge, not its padding.
- **A label is not an element of its own for screen readers**: its field gives its text to the control as the name
  (`FieldContext::name`), so it is not read twice. A label outside a Field names nothing: such a control needs an
  `accessibility_label`.

## API

- `src/ui/<family>/<name>.rs`: one `#[component]` per shadcn part, its props named
  as shadcn's (`variant`, `size`, `disabled`, …), its enums `PropEnum`s whose
  variants are shadcn's values (`ButtonSize::IconSm` is `"icon-sm"`). Every
  public enum is `#[non_exhaustive]`.
- `src/lib.rs`: a constructor per component taking its required content
  (`button("Save")`), and the component's types.
- Shorthands for enum props are inherent methods: `.outline()`, `.sm()`.
- An icon prop is a `Prop<IconSource>`: a built-in `IconName`, an icon set's icon or any SVG source. A string from TSX
  is a URI when it has a `:`, `/` or `.`, else a built-in name (a wrong one is NSH's prop error).
- A component that takes its items as data has a `render_item`, which nsh-base's renderer draws a row's content with.
- What shadcn exports as a class function (`buttonVariants`) is a `pub fn` here, and in TSX (`src/ui/variants.rs`).
- The app restyles a component with `.app_class("…")`, as `className` in
  shadcn: its classes come after the component's, and in one class string the
  later class wins (no `tailwind-merge` needed).

## Theming

NSH's theme is shadcn's tokens: `nsh_base::Theme`, read from shadcn's `cssVars` JSON (the registry item format of
shadcn's themes and tweakcn), each color with a light and a dark value. An app replaces it while it runs with
`set_tokens` (TSX: `setTheme`), and every class naming a token (`bg-primary`, `border-border`, `ring-ring/50`) and
every binding reading `nsh_base::theme()` follows, natively, in both appearances. So `src/theme/` is data, not a
mechanism of its own:

- `ThemeConfig` builds a theme file from shadcn's values, as shadcn's `buildTheme` does: a base color's `cssVars`, an
  accent theme's over them, and `--radius`. `src/theme/data.rs` is written by `tools/themes.py` from shadcn's
  repository: the base colors are the `cssVarsV4` of `apps/v4/public/r/colors/<name>.json` (what `shadcn init` writes),
  the accents those of `apps/v4/registry/themes.ts`. A shadcn update is a run of the script.
- `theme::from_css` reads a theme as shadcn's theme editor exports it (`:root { … } .dark { … }`, `@theme inline`'s
  derived radii) by writing it as that JSON. Values NSH cannot read as a color for one of shadcn's color tokens are an
  error naming them (NSH alone would drop them silently); shadcn v3's HSL channels (`222.2 47.4% 11.2%`) are read as
  `hsl(…)`; variables NSH draws nothing with (`--shadow-*`, `--spacing`) are left out.
- **`rounded-sm|md|lg|xl` follow `--radius` once a theme from here is applied.** In shadcn they are
  `calc(var(--radius) ± n)` (`@theme inline`). A theme here adds those as tokens (`radius-sm`, `radius-md`,
  `radius-lg`, `radius-xl`), and since NSH 0.10 a theme's `radius-<step>` is what `rounded-<step>` draws with, so the
  components' corners follow `--radius` with no change to their classes. A derived radius below zero
  (`--radius: 0` makes `radius-sm` `-4px`) is written as `max(0px, …)`: a browser draws the invalid length as none,
  NSH would drop the class.

What NSH 0.10 cannot do here:

- **NSH's default theme has no derived radii.** It has `radius` alone, so an app that applies no theme from here draws
  Tailwind's steps: with the default `0.625rem`, `rounded-md` is 6 points where shadcn's is 8 px. Applying
  `ThemeConfig::default()` (or its `to_json()` in `nsh.json` `"theme"`) gives shadcn's, as the gallery does when it
  starts.
- **Replacing, not layering.** `set_tokens` replaces the app's own `nsh.json` theme while the app runs; tokens of the
  app's own that the new theme does not have are gone until it sets them again.

## Verifying a component: side by side with shadcn

1. `examples/gallery` shows the component as shadcn's docs do, with a
   light/dark switch.
2. `tools/reference.py <component>` writes `reference/<component>.html`:
   the same layout with shadcn's exact classes and theme on Tailwind 4 in a
   browser. A browser at 880×640, device scale 2, saves
   `reference/<component>-{light,dark}.png`.
3. `cd examples/gallery && nsh test --target macos` saves
   `screenshots/<component>-{light,dark}.png` from a real macOS window.
4. `reference/compare.html?c=<component>` shows both and their difference
   (black is identical).

Known residue that is not the component's: text widths differ by fractions of
a point between Chrome and CoreText, and colors outside sRGB (the light
`destructive`) are drawn in Display P3 by Chrome and clipped to sRGB by NSH.
