import { NotebookPen } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useSendSideChatMessage,
  useSideChatMessages,
} from "@/application/useCases/sessionDurable/useSideChat";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Pane } from "@/presentation/components/ui/pane";
import { Textarea } from "@/presentation/components/ui/textarea";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Notes of the person about a conversation. No agent reads them. */
export function ConversationNotes({ sessionId }: { sessionId: string }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const notes = useSideChatMessages(sessionId).data ?? [];
  const add = useSendSideChatMessage(sessionId);
  const [open, setOpen] = useState(false);
  const [note, setNote] = useState("");
  return (
    <Pane title={t("sessions.notes")} aside={notes.length || null}>
      <p className="mb-2 text-[13px] text-text-secondary">{t("sessions.notesText")}</p>
      <Button size="xs" variant="outline" onClick={() => setOpen(true)}>
        <NotebookPen aria-hidden />
        {t("sessions.notesOpen")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("sessions.notes")}</DialogTitle>
            <DialogDescription>{t("sessions.notesText")}</DialogDescription>
          </DialogHeader>
          {notes.length > 0 ? (
            <ul className="max-h-72 space-y-3 overflow-y-auto text-sm" data-testid="sessions-notes">
              {notes.map((own) => (
                <li key={own.createdAtUnixMs}>
                  <p className="break-words whitespace-pre-wrap">{own.content}</p>
                  <p className="text-xs text-text-secondary">
                    {formats.dateTime(own.createdAtUnixMs)}
                  </p>
                </li>
              ))}
            </ul>
          ) : null}
          <form
            className="space-y-2"
            onSubmit={(event) => {
              event.preventDefault();
              add.mutate(note.trim(), { onSuccess: () => setNote("") });
            }}
          >
            <Textarea
              aria-label={t("sessions.noteWrite")}
              placeholder={t("sessions.noteWrite")}
              value={note}
              onChange={(event) => setNote(event.target.value)}
            />
            <Button type="submit" size="sm" disabled={note.trim() === "" || add.isPending}>
              {t("sessions.noteAdd")}
            </Button>
          </form>
        </DialogContent>
      </Dialog>
    </Pane>
  );
}
