import {
  Attachment,
  AttachmentAction,
  AttachmentActions,
  AttachmentContent,
  AttachmentDescription,
  AttachmentGroup,
  AttachmentMedia,
  AttachmentTitle,
} from "nsh-shadcn";

export function AttachmentExample() {
  return (
    <AttachmentGroup>
      <Attachment state="uploading">
        <AttachmentMedia icon="file-text" />
        <AttachmentContent>
          <AttachmentTitle text="report.pdf" />
          <AttachmentDescription text="Uploading · 64%" />
        </AttachmentContent>
        <AttachmentActions>
          <AttachmentAction icon="x" accessibilityLabel="Cancel the upload" />
        </AttachmentActions>
      </Attachment>
    </AttachmentGroup>
  );
}
