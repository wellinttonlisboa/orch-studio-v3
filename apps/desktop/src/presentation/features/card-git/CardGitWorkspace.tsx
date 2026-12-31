import { useNavigate } from "@tanstack/react-router";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useCardGitDiffs } from "@/application/useCases/cardGit/useCardGitDiffs";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { EntityPicker } from "@/presentation/components/common/EntityPicker";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { CardGitDiffViewer } from "@/presentation/features/card-git/CardGitDiffViewer";
import { CardGitPanel } from "@/presentation/features/card-git/CardGitPanel";
import { useErrorText } from "@/presentation/hooks/useErrorText";

type CardGitWorkspaceProps = {
  projectId: string;
  cardId: string | null;
  file: string | null;
};

/** Card worktree diffs and the Git panel. */
export function CardGitWorkspace({ projectId, cardId, file }: CardGitWorkspaceProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const navigate = useNavigate();
  const board = useBoard(projectId);
  const cards = board.data?.cards ?? [];
  const selected = cardId ?? cards[0]?.id ?? null;
  const status = useCardGitStatus(projectId, selected);
  const diffs = useCardGitDiffs(projectId, selected, file);
  const items = useMemo(
    () =>
      cards.map((card) => ({
        id: card.id,
        label: card.humanId ? `${card.humanId} · ${card.title}` : card.title,
      })),
    [cards],
  );

  const go = (nextCard: string | null, nextFile: string | null) => {
    void navigate({
      to: "/git",
      search: {
        card: nextCard ?? undefined,
        file: nextFile ?? undefined,
      },
    });
  };

  if (board.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (cards.length === 0) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("cardGit.noCards")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  return (
    <div
      className="flex min-h-0 flex-1 flex-col"
      data-workbench=""
      data-testid="card-git-workspace"
    >
      <div className="flex items-center gap-3 border-b border-border-hairline px-3 py-2">
        <EntityPicker
          mode="single"
          items={items}
          value={selected}
          onValueChange={(id) => go(id, null)}
          placeholder={t("cardGit.pickCard")}
          searchPlaceholder={t("cardGit.searchCard")}
          emptyLabel={t("cardGit.noCards")}
          data-testid="card-git-card-picker"
        />
        {status.data ? (
          <p className="truncate font-mono text-xs text-text-secondary">
            {t("cardGit.changedFiles", { count: status.data.files.length })}
          </p>
        ) : null}
      </div>
      {status.isError ? (
        <p className="p-4 text-sm text-destructive" role="alert">
          {errorText(status.error)}
        </p>
      ) : null}
      {status.data && selected ? (
        <div className="flex min-h-0 flex-1">
          <CardGitDiffViewer
            diffs={diffs.data ?? []}
            selectedPath={file}
            onSelectPath={(path) => go(selected, path)}
          />
          <CardGitPanel
            projectId={projectId}
            cardId={selected}
            status={status.data}
            selectedPath={file}
            onSelectPath={(path) => go(selected, path)}
          />
        </div>
      ) : (
        <p className="p-4 text-sm text-text-secondary">{t("state.loading")}</p>
      )}
    </div>
  );
}
