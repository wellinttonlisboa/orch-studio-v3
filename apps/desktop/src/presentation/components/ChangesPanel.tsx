import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCommitChanges } from "@/application/useCases/git/useCommitChanges";
import { useGitStatus } from "@/application/useCases/git/useGitStatus";
import { useStageFiles } from "@/application/useCases/git/useStageFiles";
import { useUnstageFiles } from "@/application/useCases/git/useUnstageFiles";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { isGitPathStaged } from "@/domain/git/gitStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { EmptyState } from "@/presentation/components/ui/empty-state";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";
import { Textarea } from "@/presentation/components/ui/textarea";

export function ChangesPanel() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const statusQuery = useGitStatus(activeProjectId);
  const stage = useStageFiles(activeProjectId);
  const unstage = useUnstageFiles(activeProjectId);
  const commit = useCommitChanges(activeProjectId);
  const [message, setMessage] = useState("");

  if (!activeProjectId) {
    return <EmptyState title={t("projects.noneActive")} className="max-w-md" />;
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
          <Badge variant="outline" className="gap-1 normal-case tracking-normal">
            {t("git.branch", { branch: status.branch })}
          </Badge>
        ) : null}
      </div>

      {statusQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {statusQuery.isError ? (
        <p className="text-sm text-[var(--color-destructive)]">{t("state.error")}</p>
      ) : null}

      {status ? (
        <>
          <p className="text-xs text-[var(--color-text-secondary)]">
            {status.isClean
              ? t("git.clean")
              : t("git.summary", { ahead: status.ahead, behind: status.behind })}
          </p>
          <SurfaceCard variant="outline" padding="none">
            <ul className="divide-y divide-[var(--color-border-hairline)]">
              {status.files.map((file) => {
                const staged = isGitPathStaged(file.kind);
                return (
                  <li key={file.path} className="flex items-center gap-3 px-4 py-2 text-sm">
                    <Checkbox
                      checked={staged}
                      onCheckedChange={() => void toggleStage(file.path, staged)}
                      aria-label={t("git.stageToggle", { path: file.path })}
                    />
                    <span className="min-w-0 flex-1 truncate font-mono text-xs">{file.path}</span>
                    <Badge variant="secondary" className="font-mono normal-case">
                      {t(`git.kind.${file.kind}`)}
                    </Badge>
                  </li>
                );
              })}
              {status.files.length === 0 ? (
                <li className="px-4 py-6 text-center text-sm text-[var(--color-text-secondary)]">
                  {t("git.noChanges")}
                </li>
              ) : null}
            </ul>
          </SurfaceCard>
          <div className="space-y-2">
            <label
              className="block text-xs text-[var(--color-text-secondary)]"
              htmlFor="commit-message"
            >
              {t("git.commit.messageLabel")}
            </label>
            <Textarea
              id="commit-message"
              value={message}
              onChange={(event) => setMessage(event.target.value)}
              placeholder={t("git.commit.messagePlaceholder")}
            />
            <Button
              animatedIcon="check"
              onClick={() => void onCommit()}
              disabled={commit.isPending || !message.trim()}
            >
              {commit.isPending ? t("state.loading") : t("git.commit.submit")}
            </Button>
          </div>
        </>
      ) : null}
    </div>
  );
}
