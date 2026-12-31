import { useTranslation } from "react-i18next";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";

type CardChangedFilesCardProps = {
  status: CardGitStatus;
  onOpenGit: () => void;
};

export function CardChangedFilesCard({ status, onOpenGit }: CardChangedFilesCardProps) {
  const { t } = useTranslation();
  return (
    <Card className="gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated p-2.5 shadow-none">
      <div className="flex items-center justify-between text-[10.5px] font-semibold tracking-wide text-text-muted uppercase">
        <span>{t("ide.changed.title")}</span>
        <span className="flex gap-1 font-mono text-[10.5px] normal-case">
          <span className="text-status-emerald">
            {t("ide.sidebar.additions", { count: status.additions })}
          </span>
          <span className="text-status-rose">
            {t("ide.sidebar.deletions", { count: status.deletions })}
          </span>
        </span>
      </div>
      <p className="text-[11px] text-text-muted">
        {t("ide.changed.files", { count: status.files.length })}
      </p>
      <Button variant="outline" size="xs" className="h-[26px] w-full" onClick={onOpenGit}>
        {t("ide.changed.openGit")}
      </Button>
    </Card>
  );
}
