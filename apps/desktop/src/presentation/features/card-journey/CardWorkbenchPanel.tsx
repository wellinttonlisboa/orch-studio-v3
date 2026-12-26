import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { CardWorkbenchDiffPanel } from "@/presentation/features/card-journey/CardWorkbenchDiffPanel";
import { LiveExecutionPanel } from "@/presentation/features/card-journey/LiveExecutionPanel";
import { SpecKitAnalyzeBanner } from "@/presentation/features/card-journey/SpecKitAnalyzeBanner";
import { SpecKitArtifactEditor } from "@/presentation/features/card-journey/SpecKitArtifactEditor";
import { SpecKitTasksPanel } from "@/presentation/features/card-journey/SpecKitTasksPanel";

const WORKBENCH_TABS = ["spec", "plan", "tasks", "diff", "agent"] as const;
type WorkbenchTab = (typeof WORKBENCH_TABS)[number];

type CardWorkbenchPanelProps = {
  projectId: string;
  cardId: string;
  initialTab?: string;
};

export function CardWorkbenchPanel({ projectId, cardId, initialTab }: CardWorkbenchPanelProps) {
  const { t } = useTranslation();
  const [tab, setTab] = useState<WorkbenchTab>(() => {
    if (initialTab && WORKBENCH_TABS.includes(initialTab as WorkbenchTab)) {
      return initialTab as WorkbenchTab;
    }
    return "spec";
  });

  useEffect(() => {
    if (initialTab && WORKBENCH_TABS.includes(initialTab as WorkbenchTab)) {
      setTab(initialTab as WorkbenchTab);
    }
  }, [initialTab]);

  return (
    <div className="space-y-4" data-testid="card-workbench-panel">
      <SpecKitAnalyzeBanner projectId={projectId} cardId={cardId} />
      <Tabs value={tab} onValueChange={(value) => setTab(value as WorkbenchTab)}>
        <TabsList data-testid="card-workbench-tabs">
          <TabsTrigger value="spec">{t("specKit.workbench.tabs.spec")}</TabsTrigger>
          <TabsTrigger value="plan">{t("specKit.workbench.tabs.plan")}</TabsTrigger>
          <TabsTrigger value="tasks">{t("specKit.workbench.tabs.tasks")}</TabsTrigger>
          <TabsTrigger value="diff">{t("specKit.workbench.tabs.diff")}</TabsTrigger>
          <TabsTrigger value="agent">{t("specKit.workbench.tabs.agent")}</TabsTrigger>
        </TabsList>
        <TabsContent value="spec">
          <SpecKitArtifactEditor
            projectId={projectId}
            cardId={cardId}
            relativePath="spec.md"
            testId="spec-kit-spec-editor"
          />
        </TabsContent>
        <TabsContent value="plan">
          <SpecKitArtifactEditor
            projectId={projectId}
            cardId={cardId}
            relativePath="plan.md"
            testId="spec-kit-plan-editor"
          />
        </TabsContent>
        <TabsContent value="tasks">
          <SpecKitTasksPanel projectId={projectId} cardId={cardId} />
        </TabsContent>
        <TabsContent value="diff">
          <CardWorkbenchDiffPanel projectId={projectId} cardId={cardId} />
        </TabsContent>
        <TabsContent value="agent">
          <LiveExecutionPanel projectId={projectId} cardId={cardId} />
        </TabsContent>
      </Tabs>
    </div>
  );
}
