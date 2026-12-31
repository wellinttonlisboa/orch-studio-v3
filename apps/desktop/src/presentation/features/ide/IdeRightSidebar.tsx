import { useNavigate } from "@tanstack/react-router";
import { Activity, CheckCheck, Files, FolderGit2, GitBranch, PanelRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { IconButton } from "@/presentation/components/common/IconButton";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { CardGitPanel } from "@/presentation/features/card-git/CardGitPanel";
import { CardPipelinePanel } from "@/presentation/features/ide/CardPipelinePanel";
import { CardWorktreeCard } from "@/presentation/features/ide/CardWorktreeCard";
import { IdeChecksPanel } from "@/presentation/features/ide/IdeChecksPanel";
import { IdeFilesPanel } from "@/presentation/features/ide/IdeFilesPanel";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";

type IdeRightSidebarProps = {
  projectId: string | null;
  cardId: string | null;
};

const TABS = [
  { id: "card", icon: Activity, labelKey: "ide.right.pipeline" },
  { id: "git", icon: GitBranch, labelKey: "ide.right.git" },
  { id: "files", icon: Files, labelKey: "ide.right.files" },
  { id: "checks", icon: CheckCheck, labelKey: "ide.right.checks" },
] as const;

export function IdeRightSidebar({ projectId, cardId }: IdeRightSidebarProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const tab = useIdeStore((s) => s.rightTab);
  const setRightTab = useIdeStore((s) => s.setRightTab);
  const setRightOpen = useIdeStore((s) => s.setRightOpen);
  const status = useCardGitStatus(projectId, cardId).data;
  const fileCount = status?.files.length ?? 0;

  return (
    <aside
      className="flex h-full min-h-0 flex-col border-l border-border-hairline bg-surface-right"
      data-testid="ide-right-sidebar"
    >
      <div className="flex h-titlebar shrink-0 items-center gap-1 border-b border-border-hairline px-2.5">
        {TABS.map((item) => {
          const Icon = item.icon;
          return (
            <button
              key={item.id}
              type="button"
              title={t(item.labelKey)}
              aria-label={t(item.labelKey)}
              data-testid={
                item.id === "git"
                  ? "ide-right-git"
                  : item.id === "files"
                    ? "ide-right-files"
                    : `ide-right-${item.id}`
              }
              className={cn(
                "relative grid size-7 place-items-center rounded-md text-text-muted",
                tab === item.id && "bg-frame-active text-text-primary",
              )}
              onClick={() => setRightTab(item.id)}
            >
              <Icon className="size-[15px]" strokeWidth={1.75} aria-hidden />
              {item.id === "git" && fileCount > 0 ? (
                <span className="absolute top-0.5 right-0.5 grid h-3 min-w-3 place-items-center rounded-full border border-border-subtle bg-surface-docked px-0.5 text-[8.5px] font-bold text-text-secondary">
                  {fileCount}
                </span>
              ) : null}
            </button>
          );
        })}
        <IconButton
          icon={PanelRight}
          label={t("ide.layout.right")}
          className="ml-auto"
          data-testid="ide-layout-right"
          onClick={() => setRightOpen(false)}
        />
      </div>
      {!projectId || !cardId ? (
        <ShellEmptyState testId="ide-right-empty" icon={FolderGit2} title={t("ide.right.empty")} />
      ) : tab === "card" ? (
        <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 py-3.5">
          <CardPipelinePanel
            projectId={projectId}
            cardId={cardId}
            onNext={() => void navigate({ to: "/board/$cardId", params: { cardId } })}
          />
          {status ? (
            <CardWorktreeCard
              projectId={projectId}
              cardId={cardId}
              status={status}
              onCommit={() => setRightTab("git")}
            />
          ) : null}
        </div>
      ) : tab === "git" ? (
        <div className="min-h-0 flex-1 overflow-auto">
          {status ? (
            <CardGitPanel
              projectId={projectId}
              cardId={cardId}
              cardTitle={status.humanId}
              status={status}
              selectedPath={null}
              className="w-full"
              onSelectPath={(path) =>
                void navigate({ to: "/git", search: { card: cardId, file: path } })
              }
            />
          ) : null}
        </div>
      ) : tab === "files" ? (
        <div className="flex min-h-0 flex-1 flex-col overflow-hidden p-2.5">
          {status ? <IdeFilesPanel projectId={projectId} status={status} /> : null}
        </div>
      ) : (
        <div className="p-2.5">
          <IdeChecksPanel status={status} />
        </div>
      )}
    </aside>
  );
}
