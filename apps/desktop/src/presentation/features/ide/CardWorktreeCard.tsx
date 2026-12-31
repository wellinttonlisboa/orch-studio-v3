import { GitCommitHorizontal, RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCommitCardGit } from "@/application/useCases/cardGit/useCommitCardGit";
import { useSyncCardGit } from "@/application/useCases/cardGit/useSyncCardGit";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";
import { SectionHeader } from "@/presentation/components/common/SectionHeader";

type CardWorktreeCardProps = {
  projectId: string;
  cardId: string;
  status: CardGitStatus;
  onCommit: () => void;
};

export function CardWorktreeCard({ projectId, cardId, status, onCommit }: CardWorktreeCardProps) {
  const { t } = useTranslation();
  const sync = useSyncCardGit(projectId, cardId);
  const commit = useCommitCardGit(projectId, cardId);

  return (
    <section>
      <div className="mb-2 h-px bg-border-hairline" />
      <SectionHeader
        className="px-0"
        title={t("ide.worktree.title")}
        meta={<span className="text-status-emerald">{t("ide.worktree.isolated")}</span>}
      />
      <div className="mb-2 flex items-center justify-between text-[12px] text-text-muted">
        <span className="font-mono text-[11.5px] text-text-secondary">{status.branch}</span>
        <span className="font-mono text-[11px]">
          {t("ide.status.aheadBehind", { ahead: status.ahead, behind: status.behind })}
        </span>
      </div>
      <div className="grid grid-cols-2 gap-1.5">
        <button
          type="button"
          className="inline-flex h-7 items-center justify-center gap-1 rounded-md bg-surface-docked text-[12px] font-medium text-text-primary"
          disabled={sync.isPending}
          onClick={() => sync.mutate()}
        >
          <RefreshCw className="size-3" aria-hidden />
          {t("cardGit.sync")}
        </button>
        <button
          type="button"
          className="inline-flex h-7 items-center justify-center gap-1 rounded-md bg-surface-docked text-[12px] font-medium text-text-primary"
          disabled={commit.isPending}
          onClick={onCommit}
        >
          <GitCommitHorizontal className="size-3" aria-hidden />
          {t("cardGit.commit")}
        </button>
      </div>
    </section>
  );
}
