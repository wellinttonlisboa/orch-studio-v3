import { useNavigate } from "@tanstack/react-router";
import { Check, GitBranch, MessageSquare, Share2, Undo2 } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useApproveInitiativeContract } from "@/application/useCases/initiative/useApproveInitiativeContract";
import { useCancelInitiative } from "@/application/useCases/initiative/useCancelInitiative";
import { useRequestInitiativeChanges } from "@/application/useCases/initiative/useRequestInitiativeChanges";
import { useReviewInitiativeChangeset } from "@/application/useCases/initiative/useReviewInitiativeChangeset";
import { useShowInitiative } from "@/application/useCases/initiative/useShowInitiative";
import { useStopInitiative } from "@/application/useCases/initiative/useStopInitiative";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import { useListProjectWorkspaces } from "@/application/useCases/workspace/useListProjectWorkspaces";
import type { ContractKind } from "@/domain/initiative/sharedContract";
import { iconOf } from "@/domain/project/projectIcon";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { Textarea } from "@/presentation/components/ui/textarea";
import { InitiativeChangesetTable } from "@/presentation/features/initiative/InitiativeChangesetTable";
import { InitiativeContractBody } from "@/presentation/features/initiative/InitiativeContractBody";
import { InitiativeWaveBoard } from "@/presentation/features/initiative/InitiativeWaveBoard";
import { checkDetail } from "@/presentation/features/initiative/initiativeCheckDetail";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

const KINDS: ContractKind[] = ["openapi", "avro", "types"];

/** Initiative page: contract approval, running waves, and the linked changeset. */
export function InitiativeDetail({ initiativeId }: { initiativeId: string }) {
  const { t } = useTranslation();
  const { shortAgo } = useFormats();
  const navigate = useNavigate();
  const shown = useShowInitiative(initiativeId);
  const projects = useListedProjects().data ?? [];
  const workspaces = useListProjectWorkspaces().data ?? [];
  const approve = useApproveInitiativeContract();
  const requestChanges = useRequestInitiativeChanges();
  const stop = useStopInitiative();
  const cancel = useCancelInitiative();
  const review = useReviewInitiativeChangeset();
  const [kind, setKind] = useState<ContractKind>("openapi");
  const [preview, setPreview] = useState(false);
  const [feedback, setFeedback] = useState("");
  const [confirmCancel, setConfirmCancel] = useState(false);
  const initiative = shown.data;
  const workspace = workspaces.find((own) => own.id === initiative?.workspaceId);
  const contract = useMemo(
    () => initiative?.contracts.find((own) => own.kind === kind) ?? initiative?.contracts[0],
    [initiative, kind],
  );
  if (!initiative) {
    return (
      <p className="text-sm text-text-muted" data-testid="initiative-detail">
        {shown.isError ? <RequestErrorText error={shown.error} /> : t("initiative.loading")}
      </p>
    );
  }
  const awaiting = initiative.status === "awaiting_contract_approval";
  const running =
    initiative.status === "running" ||
    initiative.status === "stopped" ||
    initiative.status === "reviewing_changeset";
  const passed = initiative.checks.filter((own) => own.passed).length;
  const implementing = initiative.children.filter((own) => own.status === "implementing").length;
  const waiting = initiative.children.filter((own) => own.status === "waiting").length;
  return (
    <div className="space-y-3" data-testid="initiative-detail">
      <header className="flex items-start justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <span className="grid size-8 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright">
              <Share2 className="size-4" aria-hidden />
            </span>
            <h1 className="text-2xl font-bold tracking-tight">{initiative.title}</h1>
            <Badge
              data-testid="initiative-status"
              className={
                awaiting ? "bg-[#fef3c7] text-status-amber" : "bg-[#dbeafe] text-status-blue"
              }
            >
              {t(`initiative.status.${initiative.status}`)}
            </Badge>
          </div>
          <p className="mt-1 flex flex-wrap items-center gap-2 text-xs text-text-muted">
            <span>{initiative.id}</span>
            <span>·</span>
            <span>
              {t("initiative.workspace", { workspace: workspace?.name ?? initiative.workspaceId })}
            </span>
            <span className="flex items-center -space-x-1">
              {initiative.projectIds.map((id) => {
                const project = projects.find((own) => own.id === id);
                return project ? (
                  <ProjectTile
                    key={id}
                    icon={iconOf(project)}
                    size="sm"
                    className="size-[18px] rounded-[5px] text-[8.5px]"
                  />
                ) : null;
              })}
            </span>
            <span>{t("initiative.repoCount", { count: initiative.projectIds.length })}</span>
            <span>·</span>
            <span>{t("initiative.created", { when: shortAgo(initiative.createdAtUnixMs) })}</span>
          </p>
        </div>
        <div className="flex items-center gap-2">
          {awaiting ? (
            <>
              <Button variant="outline" onClick={() => setConfirmCancel(true)}>
                {t("initiative.cancel")}
              </Button>
              <Button
                variant="outline"
                disabled={!feedback.trim() || requestChanges.isPending}
                onClick={() =>
                  requestChanges.mutate({ id: initiative.id, feedback: feedback.trim() })
                }
              >
                <MessageSquare className="size-4" aria-hidden />
                {t("initiative.requestChanges")}
              </Button>
              <Button
                disabled={approve.isPending || initiative.checks.some((own) => !own.passed)}
                onClick={() => approve.mutate(initiative.id)}
              >
                <Check className="size-4" aria-hidden />
                {t("initiative.approve")}
              </Button>
            </>
          ) : (
            <>
              <Button variant="outline" onClick={() => stop.mutate(initiative.id)}>
                {t("initiative.stopAll")}
              </Button>
              <Button
                variant="outline"
                className="text-status-rose"
                onClick={() => setConfirmCancel(true)}
              >
                <Undo2 className="size-4" aria-hidden />
                {t("initiative.cancelRollback")}
              </Button>
              <Button
                onClick={() => {
                  if (initiative.status === "reviewing_changeset") {
                    review.mutate(initiative.id);
                    return;
                  }
                  document.getElementById("initiative-changeset")?.scrollIntoView();
                }}
              >
                <GitBranch className="size-4" aria-hidden />
                {t("initiative.reviewChangeset")}
              </Button>
            </>
          )}
        </div>
      </header>
      {running ? (
        <div className="flex items-center gap-3 text-xs text-text-muted">
          <span className="font-medium text-text-primary">
            {t("initiative.progress", {
              done: initiative.reposDone,
              total: initiative.children.length,
              wave: initiative.currentWave,
            })}
          </span>
          <span className="flex h-1.5 flex-1 overflow-hidden rounded-full bg-surface-canvas">
            <span
              className="h-full shrink-0 bg-status-emerald"
              style={{
                width: `${initiative.children.length ? (initiative.reposDone / initiative.children.length) * 100 : 0}%`,
              }}
            />
            <span
              className="h-full shrink-0 bg-accent-brand"
              style={{
                width: `${initiative.children.length ? (implementing / initiative.children.length) * 100 : 0}%`,
              }}
            />
          </span>
          <span>
            {t("initiative.progressDetail", {
              done: initiative.reposDone,
              implementing,
              waiting,
            })}
          </span>
          {initiative.registryCommit ? (
            <span>
              {t("initiative.registry", { commit: initiative.registryCommit.slice(0, 7) })}
            </span>
          ) : null}
        </div>
      ) : null}
      {awaiting ? (
        <div className="grid grid-cols-[minmax(0,1fr)_280px] gap-4">
          <section className="rounded-xl border border-border-hairline bg-surface-elevated">
            <header className="flex items-center justify-between px-4 py-3">
              <p className="text-sm font-semibold">{t("initiative.sharedContract")}</p>
              <Tabs value={kind} onValueChange={(value) => setKind(value as ContractKind)}>
                <TabsList>
                  {KINDS.map((own) => (
                    <TabsTrigger key={own} value={own}>
                      {t(`initiative.kind.${own}`)}
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
            </header>
            <div className="flex items-center justify-between border-t border-border-hairline px-4 py-2 text-[12px]">
              <span>{contract?.path ?? ""}</span>
              <span className="flex gap-2">
                <button
                  type="button"
                  className={cn(!preview ? "font-semibold" : "text-text-muted")}
                  onClick={() => setPreview(false)}
                >
                  {t("initiative.diff")}
                </button>
                <button
                  type="button"
                  className={cn(preview ? "font-semibold" : "text-text-muted")}
                  onClick={() => setPreview(true)}
                >
                  {t("initiative.preview")}
                </button>
              </span>
            </div>
            <InitiativeContractBody body={contract?.body ?? ""} preview={preview} />
          </section>
          <div className="space-y-4">
            <section className="rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-semibold">{t("initiative.checks")}</p>
                <Badge className="bg-[#dcfce7] text-status-emerald">
                  {t("initiative.checksPassed", { count: passed })}
                </Badge>
              </div>
              <ul className="space-y-2">
                {initiative.checks.map((check) => (
                  <li key={check.kind} className="flex items-start gap-2 text-[12px]">
                    <Check
                      className={cn(
                        "mt-0.5 size-3.5 shrink-0",
                        check.passed ? "text-status-emerald" : "text-status-rose",
                      )}
                      aria-hidden
                    />
                    <span>
                      <p className="font-medium">{t(`initiative.check.${check.kind}`)}</p>
                      <p className="text-text-muted">{checkDetail(t, check.kind, check.detail)}</p>
                    </span>
                  </li>
                ))}
              </ul>
            </section>
            <section className="rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-semibold">{t("initiative.feedback")}</p>
                <span className="text-[11px] text-text-muted">
                  {t("initiative.feedbackRequired")}
                </span>
              </div>
              <Textarea
                value={feedback}
                onChange={(event) => setFeedback(event.target.value)}
                placeholder={t("initiative.feedbackPlaceholder")}
                aria-label={t("initiative.feedback")}
                className="min-h-[88px] text-[12px]"
              />
              <p className="mt-2 text-[11px] text-text-muted">{t("initiative.feedbackHint")}</p>
            </section>
          </div>
        </div>
      ) : null}
      <section>
        <div className="mb-3 flex items-center justify-between">
          <p className="text-sm font-semibold">
            {running ? t("initiative.waves") : t("initiative.plan")}{" "}
            <span className="font-normal text-text-muted">
              {t("initiative.cardCount", { count: initiative.children.length })}
            </span>
          </p>
          <p className="text-[11px] text-text-muted">{t("initiative.planHint")}</p>
        </div>
        <InitiativeWaveBoard initiative={initiative} projects={projects} running={running} />
      </section>
      {running ? (
        <>
          <div id="initiative-changeset">
            <InitiativeChangesetTable initiative={initiative} projects={projects} />
          </div>
          <div className="grid grid-cols-2 gap-4">
            <section className="rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-semibold">{t("initiative.live")}</p>
                <span className="text-[11px] text-status-blue">{t("initiative.liveNow")}</span>
              </div>
              <ul className="space-y-1 text-[12px] text-text-muted">
                {initiative.children.map((child) => (
                  <li key={child.projectId}>
                    {t("initiative.liveLine", {
                      project: child.projectId,
                      status: t(`initiative.child.${child.status}`),
                    })}
                  </li>
                ))}
              </ul>
            </section>
            <section className="rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3">
              <p className="mb-2 text-sm font-semibold">{t("initiative.rollbackTitle")}</p>
              <p className="text-[12px] text-text-muted">{t("initiative.stopHint")}</p>
              <p className="mt-2 text-[12px] text-text-muted">{t("initiative.cancelHint")}</p>
            </section>
          </div>
        </>
      ) : null}
      {approve.error || requestChanges.error || stop.error || cancel.error || review.error ? (
        <p className="text-[12px] text-status-rose">
          <RequestErrorText
            error={
              approve.error ?? requestChanges.error ?? stop.error ?? cancel.error ?? review.error
            }
          />
        </p>
      ) : null}
      <Dialog open={confirmCancel} onOpenChange={setConfirmCancel}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("initiative.cancelRollback")}</DialogTitle>
            <DialogDescription>{t("initiative.cancelConfirm")}</DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" onClick={() => setConfirmCancel(false)}>
              {t("initiative.keep")}
            </Button>
            <Button
              onClick={() =>
                cancel.mutate(
                  { id: initiative.id, confirmed: true },
                  {
                    onSuccess: () => {
                      setConfirmCancel(false);
                      void navigate({ to: "/mission-control" });
                    },
                  },
                )
              }
            >
              {t("initiative.cancelRollback")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
