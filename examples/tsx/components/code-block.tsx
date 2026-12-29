import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockTitle,
} from "nsh-shadcn";

const code = `{
  "name": "chat",
  "private": true
}`;

export function CodeBlockExample() {
  return (
    <CodeBlock>
      <CodeBlockHeader>
        <CodeBlockTitle text="package.json" icon="file-code" />
        <CodeBlockActions>
          <CodeBlockCopyButton value={code} />
        </CodeBlockActions>
      </CodeBlockHeader>
      <CodeBlockContent code={code} lineNumbers />
    </CodeBlock>
  );
}
