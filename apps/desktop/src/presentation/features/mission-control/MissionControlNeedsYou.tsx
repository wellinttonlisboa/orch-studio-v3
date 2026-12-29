import { useNavigate } from "@tanstack/react-router";
import { ShieldCheck } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useBoards } from "@/application/useCases/board/useBoards";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useProjects } from "@/application/useCases/useProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { Button } from "@/presentation/components/ui/button";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { lookOf } from "@/presentation/features/notifications/attentionLook";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useUiStore } from "@/stores/uiStore";

/** What waits for the person, in every project, including the health of each one. */
export function MissionControlNeedsYou() {
  const { t } = useTranslation();
  const { shortAgo } = useFormats();
  const cliName = useCliName();
  const goTo = useOpenAttentionItem();
  const navigate = useNavigate();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const projects = useProjects().data ?? [];
  const hub = useProjectsHub().data ?? [];
  const feed = useAttentionFeed().data ?? [];
  const working = useWorkingAgents(true).data ?? [];
  const items = feed
    .filter((own) => own.acknowledgedAtUnixMs === null)
    .toSorted((left, right) => right.createdAtUnixMs - left.createdAtUnixMs);
  const boardIds = useMemo(
    () => [...new Set(items.filter((own) => own.cardId).map((own) => own.projectId))],
    [items],
  );
  const boards = useBoards(boardIds);
  const health = hub.filter((own) => own.doctor.failCount + own.doctor.warnCount > 0);
  const count = items.length + health.length;
  if (count === 0) {
    return null;
  }
  return (
    <HomeZone
      title={t("home.needs.title")}
      count={count}
      countTone="amber"
      aside={<span className="text-xs text-text-muted">{t("missionControl.needs.aside")}</span>}
      data-testid="mission-needs-you"
    >
      <HomeFrame>
        <ul>
          {items.map((item) => {
            const { icon: Icon, tone, action } = lookOf(item);
            const project = projects.find((own) => own.id === item.projectId);
            const board = boards[boardIds.indexOf(item.projectId)];
            const card = board?.cards.find((own) => own.id === item.cardId);
            const worker = working.find((own) => own.run.cardId === item.cardId);
            const cardLine = card
              ? t("missionControl.needs.card", { title: card.title })
              : t(`settings.attention.kind.${item.kind}`, { defaultValue: item.kind });
            const when = shortAgo(item.createdAtUnixMs);
            const subtitle = worker
              ? t("missionControl.needs.line", {
                  agent: cliName(worker.run.providerSlug),
                  card: cardLine,
                  when,
                })
              : t("missionControl.needs.lineNoAgent", { card: cardLine, when });
            return (
              <li key={item.id} className="flex items-center gap-3 px-4 py-3">
                <span className={`grid size-7 shrink-0 place-items-center rounded-lg ${tone}`}>
                  <Icon className="size-4" aria-hidden />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="text-[13px] font-semibold">{item.title}</p>
                  <p className="text-xs text-text-muted">{subtitle}</p>
                </div>
                <span className="w-[144px] shrink-0">
                  <ProjectBadge project={project} name={project?.displayName ?? ""} />
                </span>
                <Button
                  size="sm"
                  className="h-7 px-3 text-xs font-semibold"
                  onClick={() => goTo(item)}
                >
                  {t(`home.needs.action.${action}`)}
                </Button>
              </li>
            );
          })}
          {health.map((entry) => {
            const project = projects.find((own) => own.id === entry.id);
            const problems = entry.doctor.failCount + entry.doctor.warnCount;
            return (
              <li key={`health-${entry.id}`} className="flex items-center gap-3 px-4 py-3">
                <span className="grid size-7 shrink-0 place-items-center rounded-lg bg-[#fef3c7] text-status-amber">
                  <ShieldCheck className="size-4" aria-hidden />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="text-[13px] font-semibold">
                    {t("missionControl.needs.health", { count: problems })}
                  </p>
                  <p className="text-xs text-text-muted">{t("nav.needsYou.section.health")}</p>
                </div>
                <span className="w-[144px] shrink-0">
                  <ProjectBadge project={project} name={entry.displayName} />
                </span>
                <Button
                  size="sm"
                  className="h-7 px-3 text-xs font-semibold"
                  onClick={() => {
                    setActiveProjectId(entry.id);
                    void navigate({ to: "/doctor" });
                  }}
                >
                  {t("nav.needsYou.openHealth")}
                </Button>
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
