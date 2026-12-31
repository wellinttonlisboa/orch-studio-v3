import { useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useBoardProjection } from "@/application/useCases/board/useBoardProjection";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useCardWorktreeStatuses } from "@/application/useCases/worktree/useCardWorktreeStatuses";
import { shortCliName } from "@/domain/ide/shortCliName";
import { SectionHeader } from "@/presentation/components/common/SectionHeader";
import { WorkspaceCardRow } from "@/presentation/features/ide/WorkspaceCardRow";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";

type IdeCardListPanelProps = {
  standalone?: boolean;
};

/** Linear list that stays visible beside the selected card panel. */
export function IdeCardListPanel({ standalone = false }: IdeCardListPanelProps) {
  const { t } = useTranslation();
  const { activeProject, activeProjectId } = useActiveProject();
  const selectedCardId = useIdeStore((s) => s.selectedCardId);
  const setSelectedCard = useIdeStore((s) => s.setSelectedCard);
  const setStackedOrigin = useShellNavStore((s) => s.setStackedOrigin);
  const cliName = useCliName();
  const navigate = useNavigate();
  const projection = useBoardProjection(activeProjectId, {});
  const worktrees = useCardWorktreeStatuses(activeProjectId);
  const cards = projection.data?.cards ?? [];

  return (
    <aside
      className={
        standalone
          ? "flex h-full min-h-0 flex-1 flex-col bg-surface-canvas"
          : "flex h-full min-h-0 w-card-list shrink-0 flex-col border-r border-border-hairline bg-surface-canvas"
      }
      data-testid="shell-card-list"
    >
      <SectionHeader
        className="h-9 border-b border-border-subtle px-3.5"
        title={t("ide.list.title", {
          project: activeProject?.displayName ?? t("ide.rail.workspaces"),
        })}
        meta={t("ide.sidebar.cards", { count: cards.length })}
      />
      <div className="min-h-0 flex-1 overflow-auto">
        {cards.map((card) => (
          <WorkspaceCardRow
            key={card.id}
            card={card}
            worktree={worktrees.data?.find((own) => own.cardId === card.id)}
            agentLabel={
              card.agentProfileSlug
                ? shortCliName(card.agentProfileSlug, cliName(card.agentProfileSlug))
                : null
            }
            selected={selectedCardId === card.id}
            density="list"
            onSelect={() => {
              setSelectedCard(activeProjectId, card.id);
              setStackedOrigin("/workspaces");
              void navigate({
                to: "/board/$cardId",
                params: { cardId: card.id },
                search: { view: "chat" },
              });
            }}
          />
        ))}
      </div>
    </aside>
  );
}
