import { GitBranch } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useAskCopyMerge } from "@/application/useCases/agentSession/useAskCopyMerge";
import { useCloseSessionCopy } from "@/application/useCases/agentSession/useCloseSessionCopy";
import { useCopyMerge } from "@/application/useCases/agentSession/useCopyMerge";
import { useDecideCopyMerge } from "@/application/useCases/agentSession/useDecideCopyMerge";
import { useSessionCopyChanges } from "@/application/useCases/agentSession/useSessionCopyChanges";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import type { CopyMerge } from "@/domain/agentSession/copyMerge";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { ConflictDialog } from "@/presentation/features/sessions/merge/ConflictDialog";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useErrorText } from "@/presentation/hooks/useErrorText";

type ConversationCopyProps = {
  session: AgentSession;
  branch: string;
  onSeeChanges: () => void;
  /** Opens the place where conflicts are decided. */
  onMerge: () => void;
};

/** The copy of the project where a conversation works, and what to do with it in the end. */
export function ConversationCopy({
  session,
  branch,
  onSeeChanges,
  onMerge,
}: ConversationCopyProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const changes = useSessionCopyChanges(session);
  const close = useCloseSessionCopy(session.projectId, session.id);
  const [open, setOpen] = useState<"bring" | "discard" | null>(null);
  const cliName = useCliName()(session.providerSlug);
  const merge = useCopyMerge(session, false);
  const decide = useDecideCopyMerge(session.id);
  const ask = useAskCopyMerge(session.projectId, session.id);
  const [conflicts, setConflicts] = useState<CopyMerge | null>(null);
  const files = changes.data?.files ?? [];
  const commits = changes.data?.commits ?? 0;
  const busy = session.run !== null || close.isPending || merge.isFetching || ask.isPending;
  const isMerging = changes.data?.isMerging ?? false;
  // The project may have changed since the copy was made: only trying tells.
  const bring = async () => {
    const { data, error } = await merge.refetch();
    if (error) {
      toast.error(errorText(error));
    } else if (data?.conflicts.length) {
      setConflicts(data);
    } else {
      setOpen("bring");
    }
  };
  const end = (bring: boolean) => close.mutate(bring, { onSettled: () => setOpen(null) });

  return (
    <section
      className="flex flex-wrap items-center gap-x-3 gap-y-2 border-b border-border-hairline bg-surface-docked/70 px-[18px] py-2.5"
      data-testid="sessions-copy"
    >
      <GitBranch className="size-4 shrink-0 text-accent-brand-bright" aria-hidden />
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">
          <code title={branch}>{branch}</code>
        </p>
        <p className="text-[13px] text-text-muted">
          {changes.isError ? (
            <RequestErrorText error={changes.error} />
          ) : (
            [
              t(isMerging ? "sessions.merge.begun" : "sessions.copy.title"),
              t("sessions.copy.files", { count: files.length }),
              ...(commits > 0 ? [t("sessions.copy.commits", { count: commits })] : []),
            ].join(" · ")
          )}
        </p>
      </div>
      <Button size="sm" variant="outline" disabled={files.length === 0} onClick={onSeeChanges}>
        {t("sessions.copy.see")}
      </Button>
      <Button size="sm" variant="ghost" disabled={busy} onClick={() => setOpen("discard")}>
        {t("sessions.copy.discard")}
      </Button>
      {isMerging ? (
        <>
          <Button
            size="sm"
            variant="ghost"
            disabled={busy || decide.isPending}
            onClick={() => decide.mutate("start_over")}
          >
            {t("sessions.merge.startOver")}
          </Button>
          <Button size="sm" onClick={onMerge}>
            {t(session.run ? "sessions.merge.see" : "sessions.merge.resume")}
          </Button>
        </>
      ) : (
        <Button size="sm" disabled={busy || files.length === 0} onClick={() => void bring()}>
          {t("sessions.copy.bring")}
        </Button>
      )}
      {conflicts ? (
        <ConflictDialog
          merge={conflicts}
          cliName={cliName}
          onClose={() => setConflicts(null)}
          onGoOn={(asksAgent) => {
            setConflicts(null);
            onMerge();
            if (asksAgent) {
              ask.mutate([]);
            }
          }}
        />
      ) : null}

      <Dialog open={open !== null} onOpenChange={() => setOpen(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {t(open === "bring" ? "sessions.copy.bringTitle" : "sessions.copy.discardTitle")}
            </DialogTitle>
            <DialogDescription>
              {open === "bring"
                ? t("sessions.copy.bringText", { count: files.length })
                : t("sessions.copy.discardText", { branch })}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" onClick={() => setOpen(null)}>
              {t("common.cancel")}
            </Button>
            {open === "bring" ? (
              <Button disabled={busy} onClick={() => end(true)}>
                {t("sessions.copy.bring")}
              </Button>
            ) : (
              <Button variant="destructive" disabled={busy} onClick={() => end(false)}>
                {t("sessions.copy.discard")}
              </Button>
            )}
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
