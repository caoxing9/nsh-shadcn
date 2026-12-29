# Working on this app

A TSX app on [NSH](https://nsh.dev) (native views, no web view, no DOM) with
[nsh-shadcn](https://caoxing9.github.io/nsh-shadcn/) for its UI.

- Use nsh-shadcn's components before writing a control. A component's props and examples:
  `https://caoxing9.github.io/nsh-shadcn/components/<id>.md` (index: <https://caoxing9.github.io/nsh-shadcn/llms.txt>).
  Look a prop up, do not guess it.
- Style with Tailwind classes in `class`. Colors are the theme's tokens (`bg-background`, `text-muted-foreground`), never
  fixed ones, so dark mode and themes work.
- A component's function runs once. What changes is a `signal`, read where it is used: `{count()}`. Use `<If>` for a
  branch and `<Each>` for a list; do not destructure props.
- A model is a `Model` (`model/types.ts`); a tool is an entry of `TOOLS` and a case of `runTool` (`model/tools.ts`).
  The model's text and tool input are untrusted: check them before acting on them.
- Never write an API key to storage or to the source.

Check with `nsh check` and `nsh test`; add a test to `tests/app.test.tsx` for what a user can do. `network` in a test's
`open` stands in for the server, a reply streamed in `parts` included.
