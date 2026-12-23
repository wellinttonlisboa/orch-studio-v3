import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import {
  useCommitChanges,
  useGitStatus,
  useStageFiles,
  useUnstageFiles,
} from "@/application/useCases/useGitStatus";
import { isGitPathStaged } from "@/domain/git/gitStatus";

export function ChangesPanel() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const statusQuery = useGitStatus(activeProjectId);
  const stage = useStageFiles(activeProjectId);
  const unstage = useUnstageFiles(activeProjectId);
  const commit = useCommitChanges(activeProjectId);
  const [message, setMessage] = useState("");

  if (!activeProjectId) {
    return <p className="text-sm text-[var(--color-text-secondary)]">{t("projects.noneActive")}</p>;
  }

  const toggleStage = async (path: string, staged: boolean) => {
    if (staged) {
      await unstage.mutateAsync([path]);
    } else {
      await stage.mutateAsync([path]);
    }
  };

  const onCommit = async () => {
    const trimmed = message.trim();
    if (!trimmed) {
      return;
    }
    await commit.mutateAsync(trimmed);
    setMessage("");
  };

  const status = statusQuery.data;

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="text-lg font-semibold">{t("git.section.title")}</h2>
        {status?.branch ? (
          <span className="text-xs text-[var(--color-text-secondary)]">
            {t("git.branch", { branch: status.branch })}
          </span>
        ) : null}
      </div>

      {statusQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {statusQuery.isError ? <p className="text-sm text-red-500">{t("state.error")}</p> : null}

      {status ? (
        <>
          <p className="text-xs text-[var(--color-text-secondary)]">
            {status.isClean
              ? t("git.clean")
              : t("git.summary", { ahead: status.ahead, behind: status.behind })}
          </p>
          <ul className="divide-y divide-[var(--color-border-subtle)] rounded-lg border border-[var(--color-border-subtle)]">
            {status.files.map((file) => {
              const staged = isGitPathStaged(file.kind);
              return (
                <li key={file.path} className="flex items-center gap-3 px-4 py-2 text-sm">
                  <input
                    type="checkbox"
                    checked={staged}
                    onChange={() => void toggleStage(file.path, staged)}
                    aria-label={t("git.stageToggle", { path: file.path })}
                  />
                  <span className="min-w-0 flex-1 truncate font-mono text-xs">{file.path}</span>
                  <span className="text-[10px] uppercase tracking-wide text-[var(--color-text-secondary)]">
                    {t(`git.kind.${file.kind}`)}
                  </span>
                </li>
              );
            })}
            {status.files.length === 0 ? (
              <li className="px-4 py-6 text-center text-sm text-[var(--color-text-secondary)]">
                {t("git.noChanges")}
              </li>
            ) : null}
          </ul>
          <div className="space-y-2">
            <label
              className="block text-xs text-[var(--color-text-secondary)]"
              htmlFor="commit-message"
            >
              {t("git.commit.messageLabel")}
            </label>
            <textarea
              id="commit-message"
              className="min-h-20 w-full rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1.5 text-sm"
              value={message}
              onChange={(event) => setMessage(event.target.value)}
              placeholder={t("git.commit.messagePlaceholder")}
            />
            <button
              type="button"
              className="rounded bg-[var(--color-accent)] px-3 py-1.5 text-sm text-white disabled:opacity-50"
              onClick={() => void onCommit()}
              disabled={commit.isPending || !message.trim()}
            >
              {commit.isPending ? t("state.loading") : t("git.commit.submit")}
            </button>
          </div>
        </>
      ) : null}
    </div>
  );
}
