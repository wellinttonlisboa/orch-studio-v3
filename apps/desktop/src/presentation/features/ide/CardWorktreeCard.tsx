import { GitCommitHorizontal, RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCommitCardGit } from "@/application/useCases/cardGit/useCommitCardGit";
import { useSyncCardGit } from "@/application/useCases/cardGit/useSyncCardGit";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";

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
    <Card className="gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated p-2.5 shadow-none">
      <div className="flex items-center justify-between text-[10.5px] font-semibold tracking-wide text-text-muted uppercase">
        <span>{t("ide.worktree.title")}</span>
        <Badge variant="success">{t("ide.worktree.isolated")}</Badge>
      </div>
      <p className="font-mono text-[11px] text-text-primary">{status.branch}</p>
      <p className="text-[11px] text-text-muted">
        {t("ide.worktree.base", {
          branch: status.base,
          ahead: status.ahead,
          behind: status.behind,
        })}
      </p>
      <div className="mt-0.5 flex gap-1.5">
        <Button
          variant="outline"
          size="xs"
          className="h-[26px] flex-1"
          disabled={sync.isPending}
          onClick={() => sync.mutate()}
        >
          <RefreshCw className="size-3" aria-hidden />
          {t("cardGit.sync")}
        </Button>
        <Button
          size="xs"
          className="h-[26px] flex-1"
          disabled={commit.isPending}
          onClick={onCommit}
        >
          <GitCommitHorizontal className="size-3" aria-hidden />
          {t("cardGit.commit")}
        </Button>
      </div>
    </Card>
  );
}
