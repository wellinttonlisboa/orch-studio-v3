import { useNavigate } from "@tanstack/react-router";
import { ArrowRight, FileText, GitBranch, Lock } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ChildCard } from "@/domain/initiative/childCard";
import type { Initiative } from "@/domain/initiative/initiative";
import { shortCardId } from "@/domain/initiative/shortCardId";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { CliLogo } from "@/presentation/components/CliLogo";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import {
  ApprovedPill,
  ChildStatusPill,
} from "@/presentation/features/initiative/InitiativeStatusPill";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

type InitiativeWaveBoardProps = {
  initiative: Initiative;
  projects: Project[];
  running: boolean;
};

function ProjectMark({ project, name }: { project: Project | undefined; name: string }) {
  if (!project) {
    return (
      <span className="grid size-[18px] place-items-center rounded-[5px] bg-slate-600 text-[8.5px] font-bold text-white">
        {name.slice(0, 2).toUpperCase()}
      </span>
    );
  }
  return (
    <ProjectTile
      icon={iconOf(project)}
      size="sm"
      className="size-[18px] rounded-[5px] text-[8.5px]"
    />
  );
}

function MountBadge({ project, name }: { project: Project | undefined; name: string }) {
  return (
    <span className="inline-flex items-center gap-1 rounded-md border border-border-hairline bg-surface-elevated px-1 py-0.5 text-[10px] font-medium">
      <ProjectMark project={project} name={name} />
      {project?.displayName ?? name}
    </span>
  );
}

function WaveCard({
  child,
  projects,
  running,
  providerSlug,
}: {
  child: ChildCard;
  projects: Project[];
  running: boolean;
  providerSlug: string;
}) {
  const { t } = useTranslation();
  const project = projects.find((own) => own.id === child.projectId);
  const displayId = shortCardId(project?.displayName ?? child.projectId, child.cardId);
  return (
    <div
      className={cn(
        "rounded-xl border bg-surface-elevated px-3 py-2",
        child.status === "implementing" ? "border-accent-brand" : "border-border-hairline",
      )}
    >
      <div className="flex items-center gap-1.5">
        <ProjectMark project={project} name={child.projectId} />
        <span className="truncate text-[12px] font-semibold">
          {project?.displayName ?? child.projectId}
        </span>
        <span className="ml-auto font-mono text-[11px] text-text-muted">
          {displayId ?? t("initiative.cardIdMissing")}
        </span>
      </div>
      <p className="mt-1 text-[13px] font-semibold">{child.title}</p>
      <div className="mt-1.5 flex items-center justify-between gap-2">
        {running ? (
          <ChildStatusPill status={child.status} />
        ) : (
          <span className="inline-flex items-center gap-1 rounded-md bg-surface-canvas px-1.5 py-0.5 text-[11px] font-medium text-text-muted">
            <Lock className="size-3" aria-hidden />
            {t("initiative.awaitingContract")}
          </span>
        )}
        <CliLogo slug={providerSlug} className="size-6" />
      </div>
      <div className="mt-2 rounded-lg bg-surface-canvas px-2 py-1.5">
        <p className="flex items-center gap-1 text-[11px] text-text-muted">
          {child.producer ? (
            <>
              <GitBranch className="size-3" aria-hidden />
              {t("initiative.producerIsolated")}
            </>
          ) : (
            <>
              <Lock className="size-3" aria-hidden />
              {running && child.status !== "waiting"
                ? t("initiative.mountedReadOnly")
                : t("initiative.mountReadOnly")}
            </>
          )}
        </p>
        {child.producer && child.branch ? (
          <p className="mt-0.5 truncate font-mono text-[11px] text-text-muted">{child.branch}</p>
        ) : null}
        {!child.producer && child.dependsOn.length > 0 ? (
          <div className="mt-1.5 flex flex-wrap gap-1">
            {child.dependsOn.map((dep) => (
              <MountBadge key={dep} project={projects.find((own) => own.id === dep)} name={dep} />
            ))}
          </div>
        ) : null}
      </div>
    </div>
  );
}

/** GATE plus one column per wave, inside one bordered container. */
export function InitiativeWaveBoard({ initiative, projects, running }: InitiativeWaveBoardProps) {
  const { t } = useTranslation();
  const { shortAgo } = useFormats();
  const navigate = useNavigate();
  const waves = [...new Set(initiative.children.map((own) => own.wave))].sort((a, b) => a - b);
  const approved = Boolean(initiative.approvedAtUnixMs) || running;
  return (
    <div className="rounded-xl border border-border-hairline bg-surface-elevated px-3 py-2">
      <div className="flex items-stretch gap-2 overflow-x-auto pb-1">
        <div className="min-w-[160px] flex-1">
          <p className="mb-2 text-[11px] font-semibold tracking-wide text-text-muted uppercase">
            {t("initiative.gate")}
          </p>
          <div
            className={cn(
              "rounded-xl border px-3 py-2",
              initiative.status === "awaiting_contract_approval"
                ? "border-[#f5d48a] bg-[#fffbeb]"
                : "border-border-hairline bg-surface-canvas",
            )}
          >
            <p className="flex items-center gap-1.5 text-[13px] font-semibold">
              <FileText className="size-3.5" aria-hidden />
              {t("initiative.sharedContract")}
              {approved ? (
                <span className="ml-auto">
                  <ApprovedPill />
                </span>
              ) : null}
            </p>
            <p className="mt-1 text-[12px] font-medium">
              {running ? initiative.title : t("initiative.approvalGate")}
            </p>
            <p className="mt-1 text-[11px] text-text-muted">
              {running ? t("initiative.contractKinds") : t("initiative.waveAfterApprove")}
            </p>
            {!running ? (
              <p className="mt-2 inline-flex items-center gap-1 rounded-md bg-[#fef3c7] px-1.5 py-0.5 text-[11px] font-medium text-status-amber">
                {t("initiative.needsYou")}
              </p>
            ) : (
              <p className="mt-2 flex items-center justify-between gap-2 text-[11px]">
                <button
                  type="button"
                  className="font-medium text-accent-brand-bright"
                  onClick={() =>
                    void navigate({
                      to: "/initiatives/$initiativeId",
                      params: { initiativeId: initiative.id },
                    })
                  }
                >
                  {t("initiative.viewContract")}
                </button>
                {initiative.approvedAtUnixMs ? (
                  <span className="text-text-muted">
                    {t("initiative.approvedAgo", {
                      when: shortAgo(initiative.approvedAtUnixMs),
                    })}
                  </span>
                ) : null}
              </p>
            )}
          </div>
        </div>
        {waves.map((wave, index) => {
          const cards = initiative.children.filter((own) => own.wave === wave);
          const waveDone = cards.every((own) => own.status === "done");
          const waveActive = cards.some(
            (own) => own.status === "implementing" || own.status === "testing",
          );
          const previousDone =
            index === 0
              ? approved
              : initiative.children
                  .filter((own) => own.wave === waves[index - 1])
                  .every((own) => own.status === "done");
          return (
            <div key={wave} className="flex min-w-0 flex-1 items-stretch gap-2">
              <ArrowRight
                className={cn(
                  "mt-10 size-4 shrink-0",
                  previousDone && (waveDone || waveActive)
                    ? "text-status-emerald"
                    : "text-text-muted",
                )}
                aria-hidden
              />
              <div className="min-w-0 flex-1">
                <p className="mb-2 flex items-center justify-between gap-2 text-[11px] font-semibold tracking-wide text-text-muted uppercase">
                  <span>{t("initiative.wave", { wave })}</span>
                  {running && waveDone ? (
                    <span className="normal-case text-status-emerald">
                      {t("initiative.child.done")}
                    </span>
                  ) : null}
                  {running && waveActive ? (
                    <span className="normal-case text-accent-brand-bright">
                      {t("initiative.active")}
                    </span>
                  ) : null}
                  {running && !waveDone && !waveActive ? (
                    <span className="normal-case">{t("initiative.waiting")}</span>
                  ) : null}
                </p>
                {cards.map((child) => (
                  <WaveCard
                    key={child.projectId}
                    child={child}
                    projects={projects}
                    running={running}
                    providerSlug={initiative.providerSlug}
                  />
                ))}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
