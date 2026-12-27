import { GitBranch } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCloseSessionCopy } from "@/application/useCases/agentSession/useCloseSessionCopy";
import { useSessionCopyChanges } from "@/application/useCases/agentSession/useSessionCopyChanges";
import type { AgentSession } from "@/domain/agentSession/agentSession";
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

type ConversationCopyProps = {
  session: AgentSession;
  branch: string;
  onSeeChanges: () => void;
};

/** The copy of the project where a conversation works, and what to do with it in the end. */
export function ConversationCopy({ session, branch, onSeeChanges }: ConversationCopyProps) {
  const { t } = useTranslation();
  const changes = useSessionCopyChanges(session);
  const close = useCloseSessionCopy(session.projectId, session.id);
  const [open, setOpen] = useState<"bring" | "discard" | null>(null);
  const files = changes.data?.files ?? [];
  const commits = changes.data?.commits ?? 0;
  const busy = session.run !== null || close.isPending;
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
              t("sessions.copy.title"),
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
      <Button size="sm" disabled={busy || files.length === 0} onClick={() => setOpen("bring")}>
        {t("sessions.copy.bring")}
      </Button>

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
