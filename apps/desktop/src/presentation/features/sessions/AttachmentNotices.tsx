import { ImageOff, ShieldAlert, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { useAttachmentText } from "@/presentation/features/sessions/useAttachmentText";
import type { MessageDraft } from "@/presentation/features/sessions/useMessageDraft";

type AttachmentNoticesProps = {
  draft: MessageDraft;
  /** The CLI, when it takes no pictures. */
  blind: string | null;
  onPickAgent: () => void;
};

/** What the person should know, or decide, before the message goes. */
export function AttachmentNotices({ draft, blind, onPickAgent }: AttachmentNoticesProps) {
  const { t } = useTranslation();
  const textOf = useAttachmentText();
  const nothing = draft.refused.length === 0 && draft.doubts.length === 0;
  if (nothing && !(blind && draft.hasImages)) {
    return null;
  }
  return (
    <div
      className="max-h-[24vh] space-y-2 overflow-y-auto"
      role="status"
      data-testid="attachment-notices"
    >
      {blind && draft.hasImages ? (
        <Notice
          icon={ImageOff}
          tone="you"
          title={t("sessions.attach.blindTitle", { cli: blind })}
          actions={
            <Button size="sm" variant="outline" onClick={onPickAgent}>
              {t("sessions.attach.otherAgent")}
            </Button>
          }
        >
          {t("sessions.attach.blindText")}
        </Notice>
      ) : null}
      {draft.refused.map((name) => (
        <Notice
          key={name}
          icon={TriangleAlert}
          tone="error"
          title={t("sessions.attach.refusedTitle", { name })}
          actions={
            <Button size="sm" variant="ghost" onClick={() => draft.forgive(name)}>
              {t("sessions.attach.take")}
            </Button>
          }
        >
          {t("sessions.attach.refusedText")}
        </Notice>
      ))}
      {draft.doubts.map(({ key, attachment }) => (
        <Notice
          key={key}
          icon={ShieldAlert}
          tone="you"
          title={t("sessions.attach.secretTitle", { name: textOf(attachment).label })}
          actions={
            <>
              <Button size="sm" variant="outline" onClick={() => draft.remove(key)}>
                {t("sessions.attach.take")}
              </Button>
              <Button size="sm" variant="ghost" onClick={() => draft.accept(key)}>
                {t("sessions.attach.anyway")}
              </Button>
            </>
          }
        >
          {t("sessions.attach.secretText")}
        </Notice>
      ))}
    </div>
  );
}
