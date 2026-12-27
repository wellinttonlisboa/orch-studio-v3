import { useTranslation } from "react-i18next";
import { AttachmentChip, AttachmentImage } from "@/presentation/components/ui/attachment";
import { useAttachmentText } from "@/presentation/features/sessions/useAttachmentText";
import type { MessageDraft } from "@/presentation/features/sessions/useMessageDraft";

/** What goes with the message that is being written. */
export function DraftAttachments({ draft }: { draft: MessageDraft }) {
  const { t } = useTranslation();
  const textOf = useAttachmentText();
  if (draft.attached.length === 0) {
    return null;
  }
  return (
    <ul
      aria-label={t("sessions.attach.label")}
      className="mb-2 flex max-h-40 flex-wrap items-end gap-1.5 overflow-y-auto"
      data-testid="draft-attachments"
    >
      {draft.attached.map(({ key, attachment }) => {
        const text = textOf(attachment);
        const takeOut = {
          label: t("sessions.attach.takeOut", { name: text.label }),
          onClick: () => draft.remove(key),
        };
        return (
          <li key={key} className="flex max-w-full min-w-0">
            {attachment.type === "image" ? (
              <AttachmentImage name={attachment.name} src={attachment.data} takeOut={takeOut} />
            ) : (
              <AttachmentChip {...text} takeOut={takeOut} />
            )}
          </li>
        );
      })}
    </ul>
  );
}
