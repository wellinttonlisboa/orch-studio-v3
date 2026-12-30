import { useNavigate } from "@tanstack/react-router";
import { ChevronDown, Lock, Workflow } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useListInitiatives } from "@/application/useCases/initiative/useListInitiatives";
import { useStopInitiative } from "@/application/useCases/initiative/useStopInitiative";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import { useListProjectWorkspaces } from "@/application/useCases/workspace/useListProjectWorkspaces";
import type { ChildCard } from "@/domain/initiative/childCard";
import type { Initiative } from "@/domain/initiative/initiative";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { ChildStatusPill } from "@/presentation/features/initiative/InitiativeStatusPill";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

function childLine(
  t: (key: string, values?: Record<string, string | number>) => string,
  child: ChildCard,
  projects: { id: string; displayName: string }[],
): string {
  if (child.status === "waiting") {
    const previous = child.dependsOn
      .map((dep) => projects.find((own) => own.id === dep)?.displayName ?? dep)
      .at(-1);
    return t("missionControl.initiative.startsAfter", {
      wave: child.wave,
      project: previous ?? "",
    });
  }
  return t("missionControl.initiative.childWave", {
    wave: child.wave,
    status: t(`initiative.child.${child.status}`),
  });
}

function InitiativeGroup({ initiative }: { initiative: Initiative }) {
  const { t } = useTranslation();
  const { elapsed } = useFormats();
  const navigate = useNavigate();
  const stop = useStopInitiative();
  const projects = useListedProjects().data ?? [];
  const workspaces = useListProjectWorkspaces().data ?? [];
  const working = useWorkingAgents(true).data ?? [];
  const [open, setOpen] = useState(true);
  const workspace = workspaces.find((own) => own.id === initiative.workspaceId);
  const implementing = initiative.children.filter((own) => own.status === "implementing").length;
  return (
    <li
      className="border-b border-border-hairline last:border-b-0"
      data-testid="mission-initiative"
    >
      <div className="mx-2 my-2 rounded-xl border border-accent-brand/30 bg-accent-muted/40">
        <div className="flex items-center gap-3 px-4 py-3">
          <button type="button" onClick={() => setOpen((own) => !own)} aria-expanded={open}>
            <ChevronDown
              className={cn("size-4 text-text-muted", open ? "" : "-rotate-90")}
              aria-hidden
            />
          </button>
          <span className="grid size-7 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright">
            <Workflow className="size-4" aria-hidden />
          </span>
          <div className="min-w-0 flex-1">
            <p className="flex items-center gap-2 text-[13px] font-semibold">
              {initiative.title}
              <span className="rounded-md bg-accent-muted px-1.5 py-0.5 text-[10px] font-medium text-accent-brand-bright">
                {t("missionControl.initiative.badge")}
              </span>
            </p>
            <p className="text-xs text-text-muted">
              {t("missionControl.initiative.runningLine", {
                workspace: workspace?.name ?? initiative.workspaceId,
              })}{" "}
              <button
                type="button"
                className="text-accent-brand-bright"
                onClick={() =>
                  void navigate({
                    to: "/initiatives/$initiativeId",
                    params: { initiativeId: initiative.id },
                  })
                }
              >
                {t("missionControl.initiative.viewContract")}
              </button>
            </p>
          </div>
          <div className="w-[160px] shrink-0">
            <p className="text-[11px] text-text-muted">
              {t("initiative.progress", {
                done: initiative.reposDone,
                total: initiative.children.length,
                wave: initiative.currentWave,
              })}
            </p>
            <span className="mt-1 flex h-1.5 overflow-hidden rounded-full bg-surface-canvas">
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
          </div>
          <Button
            size="sm"
            variant="outline"
            className="h-7 px-2.5 text-xs"
            onClick={() => stop.mutate(initiative.id)}
          >
            {t("initiative.stopAll")}
          </Button>
          <Button
            size="sm"
            variant="outline"
            className="h-7 px-2.5 text-xs text-status-rose"
            onClick={() =>
              void navigate({
                to: "/initiatives/$initiativeId",
                params: { initiativeId: initiative.id },
              })
            }
          >
            {t("missionControl.request.cancel")}
          </Button>
          <Button
            size="sm"
            className="h-7 px-2.5 text-xs"
            onClick={() =>
              void navigate({
                to: "/initiatives/$initiativeId",
                params: { initiativeId: initiative.id },
              })
            }
          >
            {t("initiative.reviewChangeset")}
          </Button>
        </div>
        {open
          ? initiative.children.map((child) => {
              const project = projects.find((own) => own.id === child.projectId);
              const run = working.find((own) => own.run.id === child.runId);
              return (
                <div
                  key={child.projectId}
                  className="flex items-center gap-3 border-t border-accent-brand/15 px-4 py-3 pl-12"
                >
                  {child.status === "waiting" ? (
                    <span className="grid size-7 place-items-center rounded-md bg-surface-canvas text-text-muted">
                      <Lock className="size-3.5" aria-hidden />
                    </span>
                  ) : (
                    <CliLogo slug={initiative.providerSlug} className="size-7" />
                  )}
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-[13px] font-semibold">{child.title}</p>
                    <p className="flex flex-wrap items-center gap-1 truncate text-xs text-text-muted">
                      <span>{childLine(t, child, projects)}</span>
                      {child.dependsOn.map((dep) => (
                        <span
                          key={dep}
                          className="inline-flex items-center gap-1 rounded-md border border-border-hairline px-1.5 py-0.5 text-[10px]"
                        >
                          <Lock className="size-2.5" aria-hidden />
                          {t("missionControl.initiative.mountReadOnly", {
                            project: projects.find((own) => own.id === dep)?.displayName ?? dep,
                          })}
                        </span>
                      ))}
                    </p>
                  </div>
                  <span className="w-[144px] shrink-0">
                    <ProjectBadge project={project} name={child.projectId} />
                  </span>
                  <span className="w-[140px] shrink-0">
                    <ChildStatusPill status={child.status} />
                  </span>
                  <span className="w-[56px] shrink-0 text-xs text-text-muted tabular-nums">
                    {run ? elapsed(Date.now() - run.run.startedAtUnixMs) : ""}
                  </span>
                  <Button
                    size="sm"
                    variant="docked"
                    className="h-7 px-2.5 text-xs"
                    onClick={() =>
                      void navigate({
                        to: "/initiatives/$initiativeId",
                        params: { initiativeId: initiative.id },
                      })
                    }
                  >
                    {t("home.open")}
                  </Button>
                </div>
              );
            })
          : null}
      </div>
    </li>
  );
}

/** Running initiatives, each grouping its child cards. */
export function MissionControlInitiativeRunning() {
  const initiatives = (useListInitiatives().data ?? []).filter(
    (own) => own.status === "running" || own.status === "planning",
  );
  if (initiatives.length === 0) {
    return null;
  }
  return (
    <>
      {initiatives.map((own) => (
        <InitiativeGroup key={own.id} initiative={own} />
      ))}
    </>
  );
}
