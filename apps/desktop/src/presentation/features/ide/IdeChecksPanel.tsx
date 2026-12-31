import { useTranslation } from "react-i18next";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";

type IdeChecksPanelProps = {
  status: CardGitStatus | undefined;
};

export function IdeChecksPanel({ status }: IdeChecksPanelProps) {
  const { t } = useTranslation();
  const checks = status?.pullRequest?.checks;
  if (!checks) {
    return <p className="text-[11px] text-text-muted">{t("ide.checks.empty")}</p>;
  }
  return <p className="text-[11.5px]">{t(`cardGit.checks.${checks}`)}</p>;
}
