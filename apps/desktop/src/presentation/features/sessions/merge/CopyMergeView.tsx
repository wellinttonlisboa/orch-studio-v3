import { useNavigate } from "@tanstack/react-router";
import { GitBranch } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useAskCopyMerge } from "@/application/useCases/agentSession/useAskCopyMerge";
import { useCloseSessionCopy } from "@/application/useCases/agentSession/useCloseSessionCopy";
import { useCopyMerge } from "@/application/useCases/agentSession/useCopyMerge";
import { useDecideCopyMerge } from "@/application/useCases/agentSession/useDecideCopyMerge";
import { useStopAgentSession } from "@/application/useCases/agentSession/useStopAgentSession";
import { type AgentSession, isAskedToMerge } from "@/domain/agentSession/agentSession";
import { conflictIds, decidedOf, standingOf } from "@/domain/agentSession/copyMerge";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { LineConflict } from "@/presentation/features/sessions/merge/LineConflict";
import { MergeFiles } from "@/presentation/features/sessions/merge/MergeFiles";
import { MergeStanding } from "@/presentation/features/sessions/merge/MergeStanding";
import type { MergeActions } from "@/presentation/features/sessions/merge/mergeActions";
import { WholeFileConflict } from "@/presentation/features/sessions/merge/WholeFileConflict";
import { useCliName } from "@/presentation/hooks/useCliName";

type CopyMergeViewProps = {
  session: AgentSession;
  branch: string;
  onBack: () => void;
};

/** Joins the copy of a conversation with a project that changed too, conflict by conflict. */
export function CopyMergeView({ session, branch, onBack }: CopyMergeViewProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const cliName = useCliName()(session.providerSlug);
  const query = useCopyMerge(session, true);
  const decide = useDecideCopyMerge(session.id);
  const ask = useAskCopyMerge(session.projectId, session.id);
  const stop = useStopAgentSession(session.projectId, session.id);
  const close = useCloseSessionCopy(session.projectId, session.id);
  const [openPath, setOpenPath] = useState<string | null>(null);

  const merge = query.data;
  const working = session.run !== null || ask.isPending;
  const total = merge ? decidedOf(merge.conflicts, merge.work) : { all: 0, decided: 0 };
  const left = total.all - total.decided;
  const file =
    merge?.conflicts.find((own) => own.path === openPath) ??
    merge?.conflicts.find(
      (own) => decidedOf([own], merge.work).decided < conflictIds(own).length,
    ) ??
    merge?.conflicts[0];
  const isOpen = (path: string) => {
    const own = merge?.conflicts.find((one) => one.path === path);
    return own && merge ? decidedOf([own], merge.work).decided < conflictIds(own).length : false;
  };
  const next = merge?.conflicts.find((own) => own.path !== file?.path && isOpen(own.path));

  const actions: MergeActions = {
    cliName,
    working,
    decide: (id, answer) => {
      // It stays on this file, also when it was the first open one.
      setOpenPath(file?.path ?? null);
      decide.mutate([{ id, answer }]);
    },
    ask: (id) => ask.mutate([id]),
  };
  const bring = () =>
    close.mutate(true, {
      onSuccess: () => {
        toast.success(t("sessions.merge.done"), {
          description: t("sessions.merge.doneText"),
          action: {
            label: t("sessions.merge.commit"),
            onClick: () => void navigate({ to: "/changes" }),
          },
        });
        onBack();
      },
      // The project may have changed while the person was here.
      onError: () => void query.refetch(),
    });

  return (
    <section
      className="flex min-w-0 flex-1 flex-col bg-surface-canvas"
      data-testid="copy-merge"
      aria-label={t("sessions.copy.bring")}
    >
      <header className="flex flex-wrap items-center gap-3 border-b border-border-hairline px-[22px] py-3">
        <div className="min-w-0 flex-1">
          <h1 className="text-lg font-semibold">{t("sessions.copy.bring")}</h1>
          <p className="flex min-w-0 items-center gap-2 text-[13px] text-text-secondary">
            <GitBranch className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
            <code className="truncate">{branch}</code>
            <span className="shrink-0">{t("sessions.merge.toProject")}</span>
          </p>
        </div>
        {merge ? (
          <span className="text-[13px] text-text-secondary" role="status">
            {left > 0
              ? t("sessions.merge.decided", { decided: total.decided, count: total.all })
              : t("sessions.merge.ready", {
                  count: merge.alone.length + merge.conflicts.length,
                })}
          </span>
        ) : null}
        <Button size="sm" variant="outline" onClick={onBack}>
          {t("sessions.merge.back")}
        </Button>
        <Button
          size="sm"
          disabled={!merge || left > 0 || working || close.isPending || decide.isPending}
          onClick={bring}
        >
          {t("sessions.copy.bring")}
        </Button>
      </header>
      {merge ? (
        <div className="flex min-h-0 flex-1">
          <MergeFiles merge={merge} openPath={file?.path ?? null} onOpen={setOpenPath} />
          <div className="flex min-w-0 flex-1 flex-col gap-3.5 overflow-y-auto px-[22px] py-4">
            <MergeStanding
              merge={merge}
              cliName={cliName}
              working={ask.isPending || isAskedToMerge(session)}
              onSee={onBack}
              onStop={() => stop.mutate()}
              onAcceptAll={(ids) =>
                decide.mutate(ids.map((id) => ({ id, answer: { type: "proposed" } })))
              }
              onAskAgain={() => ask.mutate([])}
            />
            {file ? (
              <>
                <div className="flex items-center gap-3">
                  <h2 className="min-w-0 flex-1 truncate font-mono text-[13.5px] font-semibold">
                    {file.path}
                  </h2>
                  {next ? (
                    <Button size="sm" variant="outline" onClick={() => setOpenPath(next.path)}>
                      {t("sessions.merge.nextFile")}
                    </Button>
                  ) : null}
                </div>
                {file.whole ? (
                  <WholeFileConflict
                    key={file.whole.id}
                    conflict={file.whole}
                    standing={standingOf(merge.work, file.whole.id)}
                    actions={actions}
                  />
                ) : null}
                {file.lines.map((own, place) => (
                  <LineConflict
                    key={own.id}
                    conflict={own}
                    standing={standingOf(merge.work, own.id)}
                    place={place + 1}
                    count={file.lines.length}
                    actions={actions}
                  />
                ))}
              </>
            ) : (
              <p className="text-sm text-text-secondary">{t("sessions.merge.nothing")}</p>
            )}
          </div>
        </div>
      ) : (
        <p className="p-[22px] text-sm text-text-secondary" role="status">
          {query.isError ? <RequestErrorText error={query.error} /> : t("sessions.merge.looking")}
        </p>
      )}
    </section>
  );
}
