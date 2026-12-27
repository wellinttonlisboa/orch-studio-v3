import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useMessageImage } from "@/application/useCases/agentSession/useMessageImage";
import type { MessageAttachment } from "@/domain/agentSession/attachment";
import { AttachmentChip, AttachmentImage } from "@/presentation/components/ui/attachment";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { useAttachmentText } from "@/presentation/features/sessions/useAttachmentText";

type SentAttachmentsProps = {
  projectId: string;
  sessionId: string;
  attachments: MessageAttachment[];
};

/** What went with a message. */
export function SentAttachments({ projectId, sessionId, attachments }: SentAttachmentsProps) {
  const { t } = useTranslation();
  const textOf = useAttachmentText();
  if (attachments.length === 0) {
    return null;
  }
  return (
    <ul
      aria-label={t("sessions.attach.label")}
      className="flex max-w-[80%] flex-wrap items-end justify-end gap-1.5 self-end"
      data-testid="sent-attachments"
    >
      {attachments.map((own, place) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: what was sent does not change
        <li key={place} className="flex max-w-full min-w-0">
          {own.type === "image" ? (
            <SentImage projectId={projectId} sessionId={sessionId} id={own.id} name={own.name} />
          ) : (
            <AttachmentChip {...textOf(own)} />
          )}
        </li>
      ))}
    </ul>
  );
}

type SentImageProps = { projectId: string; sessionId: string; id: string; name: string };

function SentImage({ projectId, sessionId, id, name }: SentImageProps) {
  const { t } = useTranslation();
  const src = useMessageImage(projectId, sessionId, id).data ?? null;
  const [open, setOpen] = useState(false);
  return (
    <>
      <AttachmentImage
        name={name}
        src={src}
        onOpen={{ label: t("sessions.attach.open", { name }), onClick: () => setOpen(true) }}
      />
      <Dialog open={open && src !== null} onOpenChange={setOpen}>
        <DialogContent aria-describedby={undefined} className="sm:max-w-5xl">
          <DialogHeader>
            <DialogTitle className="truncate pr-8">{name}</DialogTitle>
          </DialogHeader>
          <img src={src ?? undefined} alt={name} className="mx-auto max-h-[75vh] max-w-full" />
        </DialogContent>
      </Dialog>
    </>
  );
}
