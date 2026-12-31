import { useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";

type IdeFilesPanelProps = {
  status: CardGitStatus;
};

export function IdeFilesPanel({ status }: IdeFilesPanelProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  if (status.files.length === 0) {
    return <p className="text-[11px] text-text-muted">{t("ide.files.empty")}</p>;
  }
  return (
    <ul className="flex flex-col gap-1">
      {status.files.map((file) => (
        <li key={file.path}>
          <button
            type="button"
            className="flex w-full items-center justify-between rounded px-1.5 py-1 text-left text-[11.5px] hover:bg-accent-muted"
            onClick={() =>
              void navigate({
                to: "/git",
                search: { card: status.cardId, file: file.path },
              })
            }
          >
            <span className="truncate">{file.path}</span>
            <span className="font-mono text-[10.5px] text-text-muted">
              {t("ide.sidebar.additions", { count: file.additions })}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
