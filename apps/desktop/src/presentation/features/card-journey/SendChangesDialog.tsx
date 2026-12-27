import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useSendCardChanges } from "@/application/useCases/mergeRequest/useSendCardChanges";
import type { CardChanges } from "@/domain/mergeRequest/cardChanges";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { OutgoingFileList } from "@/presentation/features/card-journey/OutgoingFileList";
import { SendFailure } from "@/presentation/features/card-journey/SendFailure";
import { useFileChoice } from "@/presentation/features/card-journey/useFileChoice";

type SendChangesDialogProps = {
  projectId: string;
  cardId: string;
  /** Number of the merge request. */
  number: number;
  changes: CardChanges;
  onClose: () => void;
};

/** The person picks what goes in the commit. Nothing leaves the computer before the last button. */
export function SendChangesDialog({
  projectId,
  cardId,
  number,
  changes,
  onClose,
}: SendChangesDialogProps) {
  const { t } = useTranslation();
  const id = useId();
  const card = useCardJourney(projectId, cardId).data?.card;
  const choice = useFileChoice(changes.files);
  const save = useSendCardChanges(projectId, cardId);
  // Null while the person did not write there.
  const [written, setWritten] = useState<string | null>(null);
  const message = written ?? card?.title ?? "";
  const ready = choice.picked.length > 0 && message.trim() !== "" && !save.isPending;
  const go = (send: boolean) =>
    save.mutate({ commit: { files: choice.picked, message }, send }, { onSuccess: onClose });

  return (
    <Dialog open onOpenChange={(shown) => !shown && !save.isPending && onClose()}>
      <DialogContent className="sm:max-w-2xl" data-testid="send-changes">
        <DialogHeader>
          <DialogTitle>{t("mergeRequests.send.title", { number })}</DialogTitle>
          <DialogDescription className="font-mono text-xs break-all">
            {changes.sourceBranch} → {changes.targetBranch}
          </DialogDescription>
        </DialogHeader>
        <OutgoingFileList
          projectId={projectId}
          cardId={cardId}
          files={changes.files}
          choice={choice}
        />
        <div className="space-y-1.5">
          <Label htmlFor={`${id}-message`}>{t("mergeRequests.send.message")}</Label>
          <Input
            id={`${id}-message`}
            value={message}
            onChange={(event) => setWritten(event.target.value)}
          />
          <p className="text-[13px] text-text-secondary">
            {t("mergeRequests.send.explains", { count: choice.picked.length })}
          </p>
        </div>
        {save.error ? (
          <SendFailure projectId={projectId} cardId={cardId} error={save.error} onAsked={onClose} />
        ) : null}
        <DialogFooter>
          <Button type="button" variant="ghost" disabled={save.isPending} onClick={onClose}>
            {t("mergeRequests.open.cancel")}
          </Button>
          <Button type="button" variant="outline" disabled={!ready} onClick={() => go(false)}>
            {t("mergeRequests.send.onlyCommit")}
          </Button>
          <Button
            type="button"
            disabled={!ready}
            onClick={() => go(true)}
            data-testid="send-changes-send"
          >
            {t(save.isPending ? "mergeRequests.open.sending" : "mergeRequests.send.commitAndSend")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
