function wholeLines(text, [start, end]) {
  const lineStart = text.lastIndexOf("\n", start - 1) + 1;
  const nextLine = text.indexOf("\n", end);
  const lineEnd = nextLine < 0 ? text.length : nextLine;
  const before = text.slice(lineStart, start);
  if (text.slice(end, lineEnd).trim()) return [start, end];
  return before.trim() ? [lineStart + before.trimEnd().length, end] : [lineStart, Math.min(lineEnd + 1, text.length)];
}

const noComments = {
  meta: { type: "suggestion", fixable: "code" },
  create(context) {
    return {
      Program() {
        for (const comment of context.sourceCode.getAllComments()) {
          if (comment.type === "Shebang") continue;
          context.report({
            loc: comment.loc,
            message: "No comments: say it with a name, a file or DESIGN.md.",
            fix: (fixer) => fixer.removeRange(wholeLines(context.sourceCode.text, comment.range)),
          });
        }
      },
    };
  },
};

export default { meta: { name: "nsh-shadcn" }, rules: { "no-comments": noComments } };
