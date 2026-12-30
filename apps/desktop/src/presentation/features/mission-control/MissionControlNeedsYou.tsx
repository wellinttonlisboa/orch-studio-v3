import { useNavigate } from "@tanstack/react-router";
import { ShieldCheck } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useListInitiatives } from "@/application/useCases/initiative/useListInitiatives";
import { useNeedsYouAcrossProjects } from "@/application/useCases/needsYou/useNeedsYouAcrossProjects";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useProjects } from "@/application/useCases/useProjects";
import type { ProjectNeedsYouItem } from "@/domain/needsYou/collectNeedsYouAcrossProjects";
import { destinationOfNeedsYouItem } from "@/domain/needsYou/destinationOfNeedsYouItem";
import { Button } from "@/presentation/components/ui/button";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { MissionControlInitiativeNeedsYou } from "@/presentation/features/mission-control/MissionControlInitiativeNeedsYou";
import {
  initiativeCardIds,
  needsInitiativeCount,
  needsYouCardId,
} from "@/presentation/features/mission-control/missionControlInitiativeCounts";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { needsYouGroupIcon } from "@/presentation/features/needs-you/needsYouGroupIcon";
import { needsYouItemWords } from "@/presentation/features/needs-you/needsYouItemWords";
import { lookOf } from "@/presentation/features/notifications/attentionLook";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useUiStore } from "@/stores/uiStore";

function actionOf(row: ProjectNeedsYouItem): "answer" | "review" | "error" | "release" | "health" {
  if (row.item.group === "health") {
    return "health";
  }
  if (row.item.group === "conversations") {
    return "answer";
  }
  if (row.item.group === "attention") {
    return lookOf(row.item.item).action;
  }
  return "review";
}

/** What waits for the person, in every project, from the same sources as the Inbox. */
export function MissionControlNeedsYou() {
  const { t } = useTranslation();
  const { shortAgo } = useFormats();
  const cliName = useCliName();
  const goToAttention = useOpenAttentionItem();
  const navigate = useNavigate();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const projects = useProjects().data ?? [];
  const needsYou = useNeedsYouAcrossProjects();
  const feed = useAttentionFeed().data ?? [];
  const working = useWorkingAgents(true).data ?? [];
  const initiatives = useListInitiatives().data ?? [];
  const initiativeNeeds = needsInitiativeCount(initiatives);
  const childCards = initiativeCardIds(initiatives);
  const items = needsYou.items.filter((row) => {
    const cardId = needsYouCardId(row.item);
    return !(cardId && childCards.has(cardId));
  });
  if (items.length === 0 && initiativeNeeds === 0) {
    return null;
  }
  const open = (row: ProjectNeedsYouItem) => {
    setActiveProjectId(row.projectId);
    const destination = destinationOfNeedsYouItem(row.item);
    switch (destination.type) {
      case "healthCheck":
        void navigate({ to: "/doctor", search: { check: destination.checkId } });
        return;
      case "healthProblems":
        void navigate({ to: "/doctor", search: { highlight: "problems" } });
        return;
      case "boardCard":
        void navigate({
          to: "/board/$cardId",
          params: { cardId: destination.cardId },
          search: destination.tab ? { tab: destination.tab } : {},
        });
        return;
      case "attention":
        goToAttention(destination.item);
        return;
      default:
        return;
    }
  };
  return (
    <HomeZone
      title={t("home.needs.title")}
      count={items.length + initiativeNeeds}
      countTone="amber"
      aside={<span className="text-xs text-text-muted">{t("missionControl.needs.aside")}</span>}
      data-testid="mission-needs-you"
    >
      <HomeFrame>
        <MissionControlInitiativeNeedsYou />
        <ul>
          {items.map((row) => {
            const project = projects.find((own) => own.id === row.projectId);
            const words = needsYouItemWords(row.item, t);
            const boardCardId = row.item.group === "board" ? row.item.cardId : null;
            const attention =
              row.item.group === "board" && row.item.reason === "pending_approval"
                ? feed.find(
                    (own) =>
                      own.projectId === row.projectId &&
                      own.cardId === boardCardId &&
                      own.kind === "pending_approval" &&
                      own.acknowledgedAtUnixMs === null,
                  )
                : row.item.group === "attention"
                  ? row.item.item
                  : undefined;
            const worker = working.find(
              (own) =>
                own.projectId === row.projectId &&
                own.run.cardId ===
                  (row.item.group === "board" || row.item.group === "conversations"
                    ? row.item.cardId
                    : attention?.cardId),
            );
            const title = attention?.title ?? words.title;
            const cardTitle =
              row.item.group === "board" || row.item.group === "conversations"
                ? row.item.cardTitle
                : attention?.cardId
                  ? attention.title
                  : null;
            const when = attention ? shortAgo(attention.createdAtUnixMs) : null;
            const subtitle = worker
              ? t("missionControl.needs.line", {
                  agent: cliName(worker.run.providerSlug),
                  card: cardTitle
                    ? t("missionControl.needs.card", { title: cardTitle })
                    : (words.subtitle ?? t(`nav.needsYou.section.${row.item.group}`)),
                  when: when ?? "",
                })
              : attention && cardTitle
                ? t("missionControl.needs.lineNoAgent", {
                    card: t("missionControl.needs.card", { title: cardTitle }),
                    when: when ?? "",
                  })
                : (words.subtitle ?? t(`nav.needsYou.section.${row.item.group}`));
            const look = attention ? lookOf(attention) : null;
            const Icon =
              row.item.group === "board" && row.item.reason === "pending_approval"
                ? ShieldCheck
                : (look?.icon ?? needsYouGroupIcon(row.item.group));
            const tone = look?.tone ?? "bg-[#fef3c7] text-status-amber";
            const action = actionOf(row);
            return (
              <li
                key={`${row.projectId}:${row.item.id}`}
                className="flex items-center gap-3 px-4 py-3"
              >
                <span className={`grid size-7 shrink-0 place-items-center rounded-lg ${tone}`}>
                  <Icon className="size-4" aria-hidden />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="text-[13px] font-semibold">{title}</p>
                  <p className="text-xs text-text-muted">{subtitle}</p>
                </div>
                <span className="w-[144px] shrink-0">
                  <ProjectBadge project={project} name={project?.displayName ?? ""} />
                </span>
                <Button
                  size="sm"
                  className="h-7 px-3 text-xs font-semibold"
                  onClick={() => open(row)}
                >
                  {action === "health"
                    ? t("nav.needsYou.openHealth")
                    : t(`home.needs.action.${action}`)}
                </Button>
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
