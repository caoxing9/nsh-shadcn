# Typography

> Styles for headings, paragraphs, lists, etc. shadcn/ui's Typography for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/typography/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/mod.rs · shadcn/ui: https://ui.shadcn.com/docs/components/typography · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

No component of its own, as in shadcn/ui: classes on text.

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn typography() -> View {
    let column = || el("flex min-w-0 flex-1 flex-col gap-4");
    let start = |content: Text| el("flex flex-col items-start").child(content);
    el("flex flex-col gap-6")
        .child(words(
            "Taxing Laughter: The Joke Tax Chronicles",
            "text-center text-4xl font-extrabold tracking-tight text-balance",
        ))
        .child(
            el("flex flex-row items-start gap-6")
                .child(
                    column()
                        .child(words(
                            "The People of the Kingdom",
                            "border-b border-border pb-2 text-3xl font-semibold tracking-tight first:mt-0",
                        ))
                        .child(words("The Joke Tax", "text-2xl font-semibold tracking-tight"))
                        .child(words("People stopped telling jokes", "text-xl font-semibold tracking-tight"))
                        .child(words(
                            "A modal dialog that interrupts the user with important content and expects \
                             a response.",
                            "text-xl text-muted-foreground",
                        ))
                        .child(words("Are you absolutely sure?", "text-lg font-semibold")),
                )
                .child(
                    column()
                        .child(typography_p(
                            "The king, seeing how much happier his subjects were, realized the error of \
                             his ways and repealed the joke tax.",
                            true,
                        ))
                        .child(words(
                            "\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that \
                             they should pay for the privilege.\"",
                            "mt-6 border-l-2 border-border pl-6 italic",
                        ))
                        .child(start(words(
                            "@radix-ui/react-alert-dialog",
                            "relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold",
                        )))
                        .child(start(words("Email address", "text-sm leading-none font-medium")))
                        .child(words("Enter your email address.", "text-sm text-muted-foreground")),
                )
                .child(
                    column().child(typography_table()).child(
                        el("my-6 ml-6")
                            .child(typography_li("1st level of puns: 5 gold coins"))
                            .child(typography_li("2nd level of jokes: 10 gold coins"))
                            .child(typography_li("3rd level of one-liners : 20 gold coins")),
                    ),
                ),
        )
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text, View } from "nsh";

export function TypographyExample() {
  return (
    <View class="gap-4">
      <Text class="text-4xl font-extrabold tracking-tight text-balance">Taxing Laughter</Text>
      <Text class="text-2xl font-semibold tracking-tight">The Joke Tax</Text>
      <Text class="leading-7">The king repealed the joke tax.</Text>
      <Text class="border-l-2 border-border pl-6 italic">"After all, everyone enjoys a good joke."</Text>
      <Text class="text-sm text-muted-foreground">Enter your email address.</Text>
    </View>
  );
}
```
