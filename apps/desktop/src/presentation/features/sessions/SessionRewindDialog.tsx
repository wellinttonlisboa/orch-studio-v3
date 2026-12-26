import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useExecuteSessionRewind,
  usePreviewSessionRewind,
} from "@/application/useCases/sessionDurable/useSessionRewind";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { RewindMode, SessionCheckpoint } from "@/domain/sessionDurable/sessionDurable";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

type SessionRewindDialogProps = {
  sessionId: string;
  checkpoint: SessionCheckpoint | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

export function SessionRewindDialog({
  sessionId,
  checkpoint,
  open,
  onOpenChange,
}: SessionRewindDialogProps) {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const preview = usePreviewSessionRewind(sessionId);
  const execute = useExecuteSessionRewind(sessionId);
  const [mode, setMode] = useState<RewindMode>("conversation_only");

  useEffect(() => {
    if (!open || !checkpoint) {
      return;
    }
    void preview.mutateAsync(checkpoint.id);
  }, [open, checkpoint?.id, preview.mutateAsync, checkpoint]);

  const previewData = preview.data;

  const onConfirm = async () => {
    if (!checkpoint || !activeProjectId) {
      return;
    }
    await execute.mutateAsync({
      checkpointId: checkpoint.id,
      mode,
      projectId: activeProjectId,
    });
    onOpenChange(false);
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent data-testid="session-rewind-dialog">
        <DialogHeader>
          <DialogTitle>{t("sessions.rewind.title")}</DialogTitle>
          <DialogDescription>
            {checkpoint
              ? t("sessions.rewind.description", { label: checkpoint.label })
              : t("sessions.rewind.noCheckpoint")}
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-3 text-sm">
          <Field label={t("sessions.rewind.mode")}>
            <Select value={mode} onValueChange={(value) => setMode(value as RewindMode)}>
              <SelectTrigger aria-label={t("sessions.rewind.mode")}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="conversation_only">
                  {t("sessions.rewind.mode.conversationOnly")}
                </SelectItem>
                <SelectItem value="conversation_and_files">
                  {t("sessions.rewind.mode.conversationAndFiles")}
                </SelectItem>
              </SelectContent>
            </Select>
          </Field>
          {preview.isPending ? <p className="text-text-secondary">{t("state.loading")}</p> : null}
          {previewData ? (
            <div className="space-y-2 rounded-md border border-border-hairline bg-surface-2 p-3">
              <p className="text-xs text-text-muted tabular-nums">
                {t("sessions.rewind.preview.messages", {
                  count: previewData.messagesToRemove.length,
                })}
              </p>
              {mode === "conversation_and_files" ? (
                <ul className="max-h-32 overflow-auto font-mono text-xs">
                  {previewData.fileChanges.length === 0 ? (
                    <li className="text-text-muted">{t("sessions.rewind.preview.noFiles")}</li>
                  ) : (
                    previewData.fileChanges.map((change) => (
                      <li key={`${change.path}-${change.changeKind}`}>
                        {change.path} <span className="text-text-muted">({change.changeKind})</span>
                      </li>
                    ))
                  )}
                </ul>
              ) : null}
            </div>
          ) : null}
        </div>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
            {t("common.cancel")}
          </Button>
          <Button
            type="button"
            variant="destructive"
            disabled={!checkpoint || execute.isPending}
            data-testid="session-rewind-confirm"
            onClick={() => void onConfirm()}
          >
            {t("sessions.rewind.confirm")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-2">
      <Label>{label}</Label>
      {children}
    </div>
  );
}
