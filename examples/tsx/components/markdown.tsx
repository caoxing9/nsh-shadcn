import { signal, Text, View } from "nsh";
import { Button, Markdown } from "nsh-shadcn";

const answer = `CI installs with a **frozen lockfile**. Run this and commit the result:

\`\`\`sh
pnpm install
\`\`\`

See [the docs](https://pnpm.io/cli/install).`;

export function MarkdownExample() {
  const shown = signal(answer.length);
  const pressed = signal("");
  const stream = (to: number) => {
    shown.set(Math.min(to, answer.length));
    if (to < answer.length) setTimeout(() => stream(to + 4), 20);
  };
  return (
    <View class="max-w-md gap-4">
      <Markdown
        text={answer.slice(0, shown())}
        streaming={shown() < answer.length}
        size="sm"
        onLinkPress={(e) => pressed.set(e.url)}
      />
      <Button label="Stream again" variant="outline" size="sm" onPress={() => stream(0)} />
      <Text class="text-sm text-muted-foreground">{pressed()}</Text>
    </View>
  );
}
