import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { AdrsTab } from "@/presentation/features/knowledge/AdrsTab";
import { MemoriesTab } from "@/presentation/features/knowledge/MemoriesTab";
import { ProjectRequiredState } from "@/presentation/features/knowledge/ProjectRequiredState";
import { RagTab } from "@/presentation/features/knowledge/RagTab";
import { RulesTab } from "@/presentation/features/knowledge/RulesTab";

export function KnowledgeFeature() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const [tab, setTab] = useState("adrs");

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <PanelHeader
        title={t("knowledge.section.title")}
        description={t("knowledge.section.subtitle")}
      />
      {!activeProjectId ? <ProjectRequiredState messageKey="knowledge.empty.project" /> : null}
      {activeProjectId ? (
        <Tabs value={tab} onValueChange={setTab}>
          <TabsList>
            <TabsTrigger value="adrs">{t("knowledge.tab.adrs")}</TabsTrigger>
            <TabsTrigger value="rules">{t("knowledge.tab.rules")}</TabsTrigger>
            <TabsTrigger value="memories">{t("knowledge.tab.memories")}</TabsTrigger>
            <TabsTrigger value="rag">{t("knowledge.tab.rag")}</TabsTrigger>
          </TabsList>
          <TabsContent value="adrs" className="mt-4">
            <AdrsTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="rules" className="mt-4">
            <RulesTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="memories" className="mt-4">
            <MemoriesTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="rag" className="mt-4">
            <RagTab projectId={activeProjectId} />
          </TabsContent>
        </Tabs>
      ) : null}
    </section>
  );
}
