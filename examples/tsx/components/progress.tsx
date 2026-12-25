import { Progress } from "nsh-shadcn";

export function ProgressExample() {
  return (
    <Progress value={66} class="w-[60%]" accessibilityLabel="Upload" />
  );
}
