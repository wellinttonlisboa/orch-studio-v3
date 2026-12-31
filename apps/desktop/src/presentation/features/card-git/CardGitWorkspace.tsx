import { useNavigate } from "@tanstack/react-router";
import { GitBranch } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useCardGitDiffs } from "@/application/useCases/cardGit/useCardGitDiffs";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { CardGitDiffViewer } from "@/presentation/features/card-git/CardGitDiffViewer";
import { CardGitPanel } from "@/presentation/features/card-git/CardGitPanel";
import { useErrorText } from "@/presentation/hooks/useErrorText";
import { useIdeStore } from "@/stores/ideStore";

type CardGitWorkspaceProps = {
  projectId: string;
  cardId: string | null;
  file: string | null;
  /** Split panes leave the inspector tab alone. */
  syncInspector?: boolean;
};

/** Card worktree diffs and the Git panel. */
export function CardGitWorkspace({
  projectId,
  cardId,
  file,
  syncInspector = true,
}: CardGitWorkspaceProps) {
  const ideGit = useIdeStore((s) => s.rightOpen && s.rightTab === "git");
  const setSelectedCard = useIdeStore((s) => s.setSelectedCard);
  const setRightTab = useIdeStore((s) => s.setRightTab);
  const revealInTree = useIdeStore((s) => s.revealInTree);
  const { t } = useTranslation();
  const errorText = useErrorText();
  const navigate = useNavigate();
  const board = useBoard(projectId);
  const cards = board.data?.cards ?? [];
  const selected = cardId ?? cards[0]?.id ?? null;
  const card = cards.find((own) => own.id === selected);
  const status = useCardGitStatus(projectId, selected);
  const diffs = useCardGitDiffs(projectId, selected, null);
  const [paneFile, setPaneFile] = useState(file);
  const selectedPath = syncInspector ? file : paneFile;

  useEffect(() => {
    setPaneFile(file);
  }, [file]);

  useEffect(() => {
    if (selected) {
      setSelectedCard(projectId, selected);
      if (syncInspector) {
        setRightTab("git");
      }
    }
  }, [projectId, selected, setRightTab, setSelectedCard, syncInspector]);

  const go = (nextCard: string | null, nextFile: string | null) => {
    if (!syncInspector) {
      setPaneFile(nextFile);
      return;
    }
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
      <ShellEmptyState
        testId="card-git-no-cards"
        icon={GitBranch}
        title={t("cardGit.noCards")}
        description={t("board.empty")}
      />
    );
  }

  return (
    <div
      className="flex min-h-0 flex-1 flex-col"
      data-workbench=""
      data-testid="card-git-workspace"
    >
      {status.isError ? (
        <p className="p-4 text-sm text-destructive" role="alert">
          {errorText(status.error)}
        </p>
      ) : null}
      {status.data && selected ? (
        <div className="flex min-h-0 flex-1">
          {diffs.isLoading ? (
            <p className="flex-1 p-4 text-sm text-text-secondary">{t("state.loading")}</p>
          ) : (
            <CardGitDiffViewer
              projectId={projectId}
              cardId={selected}
              diffs={diffs.data ?? []}
              files={status.data.files}
              additions={status.data.additions}
              deletions={status.data.deletions}
              selectedPath={selectedPath}
              onSelectPath={(path) => go(selected, path)}
              onReveal={(path) => revealInTree(path)}
              singleFile={!syncInspector}
            />
          )}
          {ideGit || !syncInspector ? null : (
            <CardGitPanel
              projectId={projectId}
              cardId={selected}
              cardTitle={card?.title ?? status.data.humanId}
              status={status.data}
              selectedPath={selectedPath}
              onSelectPath={(path) => go(selected, path)}
            />
          )}
        </div>
      ) : (
        <p className="p-4 text-sm text-text-secondary">{t("state.loading")}</p>
      )}
    </div>
  );
}
