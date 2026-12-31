import { useNavigate } from "@tanstack/react-router";
import { ClipboardCheck, FileText, Folder, GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { CardGitPanel } from "@/presentation/features/card-git/CardGitPanel";
import { CardChangedFilesCard } from "@/presentation/features/ide/CardChangedFilesCard";
import { CardPipelinePanel } from "@/presentation/features/ide/CardPipelinePanel";
import { CardTasksCard } from "@/presentation/features/ide/CardTasksCard";
import { CardWorktreeCard } from "@/presentation/features/ide/CardWorktreeCard";
import { IdeChecksPanel } from "@/presentation/features/ide/IdeChecksPanel";
import { IdeFilesPanel } from "@/presentation/features/ide/IdeFilesPanel";
import { useIdeStore } from "@/stores/ideStore";

type IdeRightSidebarProps = {
  projectId: string | null;
  cardId: string | null;
};

export function IdeRightSidebar({ projectId, cardId }: IdeRightSidebarProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const tab = useIdeStore((s) => s.rightTab);
  const setRightTab = useIdeStore((s) => s.setRightTab);
  const status = useCardGitStatus(projectId, cardId).data;
  const fileCount = status?.files.length ?? 0;

  if (!projectId || !cardId) {
    return (
      <aside className="flex h-full min-h-0 w-[276px] shrink-0 flex-col border-l border-border-hairline bg-surface-canvas p-3 text-[11px] text-text-muted">
        {t("ide.right.empty")}
      </aside>
    );
  }

  return (
    <aside
      className="flex h-full min-h-0 flex-col border-l border-border-hairline bg-surface-canvas"
      data-testid="ide-right-sidebar"
    >
      <Tabs
        className="min-h-0 flex-1"
        value={tab}
        onValueChange={(value) => setRightTab(value as typeof tab)}
      >
        <TabsList
          variant="panel"
          className="h-[34px] w-full justify-start gap-1 bg-surface-elevated px-2"
        >
          <TabsTrigger
            value="card"
            className="gap-1 text-[11.5px] data-[state=active]:text-accent-brand"
          >
            <FileText className="size-3.5" aria-hidden />
            {t("ide.right.card")}
          </TabsTrigger>
          <TabsTrigger
            value="git"
            className="gap-1 text-[11.5px] data-[state=active]:text-accent-brand"
            data-testid="ide-right-git"
          >
            <GitBranch className="size-3.5" aria-hidden />
            {t("ide.right.git")}
            <span className="text-[10px] font-semibold text-accent-brand">{fileCount}</span>
          </TabsTrigger>
          <TabsTrigger
            value="files"
            className="gap-1 text-[11.5px] data-[state=active]:text-accent-brand"
            data-testid="ide-right-files"
          >
            <Folder className="size-3.5" aria-hidden />
            {t("ide.right.files")}
          </TabsTrigger>
          <TabsTrigger
            value="checks"
            className="gap-1 text-[11.5px] data-[state=active]:text-accent-brand"
          >
            <ClipboardCheck className="size-3.5" aria-hidden />
            {t("ide.right.checks")}
          </TabsTrigger>
        </TabsList>
        <TabsContent
          value="card"
          className="flex min-h-0 flex-1 flex-col gap-2.5 overflow-auto p-2.5"
        >
          <CardPipelinePanel
            projectId={projectId}
            cardId={cardId}
            onNext={() => void navigate({ to: "/board/$cardId", params: { cardId } })}
          />
          {status ? (
            <>
              <CardWorktreeCard
                projectId={projectId}
                cardId={cardId}
                status={status}
                onCommit={() => setRightTab("git")}
              />
              <CardTasksCard projectId={projectId} cardId={cardId} />
              <CardChangedFilesCard status={status} onOpenGit={() => setRightTab("git")} />
            </>
          ) : null}
        </TabsContent>
        <TabsContent value="git" className="min-h-0 flex-1 overflow-auto">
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
        </TabsContent>
        <TabsContent value="files" className="flex min-h-0 flex-1 flex-col overflow-hidden p-2.5">
          {status ? <IdeFilesPanel projectId={projectId} status={status} /> : null}
        </TabsContent>
        <TabsContent value="checks" className="p-2.5">
          <IdeChecksPanel status={status} />
        </TabsContent>
      </Tabs>
    </aside>
  );
}
