import { ArrowRight, FileText, GitBranch, Lock } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Initiative } from "@/domain/initiative/initiative";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { Badge } from "@/presentation/components/ui/badge";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { cn } from "@/presentation/lib/cn";

type InitiativeWaveBoardProps = {
  initiative: Initiative;
  projects: Project[];
  running: boolean;
};

/** GATE plus one column per wave. */
export function InitiativeWaveBoard({ initiative, projects, running }: InitiativeWaveBoardProps) {
  const { t } = useTranslation();
  const waves = [...new Set(initiative.children.map((own) => own.wave))].sort((a, b) => a - b);
  const projectOf = (id: string) => projects.find((own) => own.id === id);
  return (
    <div className="flex items-stretch gap-2 overflow-x-auto pb-1">
      <div className="min-w-[160px] flex-1">
        <p className="mb-2 text-[11px] font-semibold tracking-wide text-text-muted uppercase">
          {t("initiative.gate")}
        </p>
        <div
          className={cn(
            "rounded-xl border px-3 py-3",
            initiative.status === "awaiting_contract_approval"
              ? "border-[#f5d48a] bg-[#fffbeb]"
              : "border-border-hairline bg-surface-elevated",
          )}
        >
          <p className="flex items-center gap-1.5 text-[13px] font-semibold">
            <FileText className="size-3.5" aria-hidden />
            {t("initiative.sharedContract")}
            {running || initiative.approvedAtUnixMs ? (
              <Badge className="ml-auto bg-[#dcfce7] text-status-emerald">
                {t("initiative.approved")}
              </Badge>
            ) : null}
          </p>
          <p className="mt-1 text-[12px] text-text-muted">
            {running ? t("initiative.contractKinds") : t("initiative.approvalGate")}
          </p>
          {!running ? (
            <>
              <p className="mt-2 text-[11px] text-text-muted">{t("initiative.waveAfterApprove")}</p>
              <p className="mt-2 text-[11px] font-medium text-status-amber">
                {t("initiative.needsYou")}
              </p>
            </>
          ) : (
            <p className="mt-2 text-[11px] text-text-muted">
              {initiative.contracts.map((own) => own.path).join(" · ")}
            </p>
          )}
        </div>
      </div>
      {waves.map((wave) => {
        const cards = initiative.children.filter((own) => own.wave === wave);
        const waveDone = cards.every((own) => own.status === "done");
        const waveActive = cards.some(
          (own) => own.status === "implementing" || own.status === "testing",
        );
        return (
          <div key={wave} className="flex min-w-0 flex-1 items-stretch gap-2">
            <ArrowRight className="mt-10 size-4 shrink-0 text-text-muted" aria-hidden />
            <div className="min-w-0 flex-1">
              <p className="mb-2 flex items-center gap-2 text-[11px] font-semibold tracking-wide text-text-muted uppercase">
                {t("initiative.wave", { wave })}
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
              {cards.map((child) => {
                const project = projectOf(child.projectId);
                return (
                  <div
                    key={child.projectId}
                    className={cn(
                      "rounded-xl border bg-surface-elevated px-3 py-3",
                      child.status === "implementing"
                        ? "border-accent-brand"
                        : "border-border-hairline",
                    )}
                  >
                    <div className="flex items-center gap-1.5">
                      {project ? (
                        <ProjectTile
                          icon={iconOf(project)}
                          size="sm"
                          className="size-[18px] rounded-[5px] text-[8.5px]"
                        />
                      ) : null}
                      <span className="truncate text-[12px] font-semibold">
                        {project?.displayName ?? child.projectId}
                      </span>
                      {child.cardId ? (
                        <span className="ml-auto text-[11px] text-text-muted">{child.cardId}</span>
                      ) : null}
                    </div>
                    <p className="mt-1 text-[13px] font-semibold">{child.title}</p>
                    {running ? (
                      <p
                        className={cn(
                          "mt-1 inline-flex items-center rounded-md px-1.5 py-0.5 text-[11px] font-medium",
                          child.status === "done"
                            ? "bg-[#dcfce7] text-status-emerald"
                            : child.status === "implementing" || child.status === "testing"
                              ? "bg-[#dbeafe] text-status-blue"
                              : "bg-[#fef3c7] text-status-amber",
                        )}
                      >
                        {t(`initiative.child.${child.status}`)}
                      </p>
                    ) : (
                      <p className="mt-1 text-[11px] text-text-muted">
                        {child.producer
                          ? t("initiative.producerWorktree")
                          : t("initiative.awaitingContract")}
                      </p>
                    )}
                    <p className="mt-2 flex items-center gap-1 text-[11px] text-text-muted">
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
                    {child.branch ? (
                      <p className="mt-1 truncate text-[11px] text-text-muted">{child.branch}</p>
                    ) : null}
                    {child.dependsOn.length > 0 ? (
                      <div className="mt-2 flex flex-wrap gap-1">
                        {child.dependsOn.map((dep) => (
                          <span
                            key={dep}
                            className="rounded-md border border-border-hairline px-1.5 py-0.5 text-[10px]"
                          >
                            {projectOf(dep)?.displayName ?? dep}
                          </span>
                        ))}
                      </div>
                    ) : null}
                  </div>
                );
              })}
            </div>
          </div>
        );
      })}
    </div>
  );
}
