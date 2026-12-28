import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAdrs } from "@/application/useCases/knowledge/useAdrs";
import { useDocumentSources } from "@/application/useCases/knowledge/useDocumentSources";
import { useMemories } from "@/application/useCases/knowledge/useMemories";
import { useRules } from "@/application/useCases/knowledge/useRules";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Button } from "@/presentation/components/ui/button";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { AdrsTab } from "@/presentation/features/knowledge/AdrsTab";
import { DocumentsTab } from "@/presentation/features/knowledge/DocumentsTab";
import { MemoryTab } from "@/presentation/features/knowledge/MemoryTab";
import { ProjectRequiredState } from "@/presentation/features/knowledge/ProjectRequiredState";
import { RulesTab } from "@/presentation/features/knowledge/RulesTab";

const TABS = ["memories", "documents", "adrs", "rules"] as const;
type Tab = (typeof TABS)[number];

/** What the agents know about the project before they begin. */
export function KnowledgeFeature() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const [tab, setTab] = useState<Tab>("memories");
  const [writing, setWriting] = useState(false);
  const documents = useDocumentSources(activeProjectId).data?.sources;
  const counts: Record<Tab, number | undefined> = {
    memories: useMemories(activeProjectId).data?.length,
    documents: documents?.reduce((sum, own) => sum + own.documents, 0),
    adrs: useAdrs(activeProjectId).data?.length,
    rules: useRules(activeProjectId).data?.length,
  };

  return (
    <section className="mx-auto w-full max-w-[1360px] space-y-4">
      <PanelHeader
        title={t("knowledge.section.title")}
        description={t("knowledge.section.subtitle")}
        actions={
          activeProjectId ? (
            <Button
              size="sm"
              onClick={() => {
                setTab("memories");
                setWriting(true);
              }}
            >
              {t("knowledge.memory.new")}
            </Button>
          ) : null
        }
      />
      {activeProjectId ? (
        <Tabs key={activeProjectId} value={tab} onValueChange={(next) => setTab(next as Tab)}>
          <TabsList variant="panel">
            {TABS.map((own) => (
              <TabsTrigger key={own} value={own} data-testid={`knowledge-tab-${own}`}>
                {t(`knowledge.tab.${own}`)}
                {counts[own] ? (
                  <span className="font-normal text-text-secondary">{counts[own]}</span>
                ) : null}
              </TabsTrigger>
            ))}
          </TabsList>
          <TabsContent value="memories" className="mt-3">
            <MemoryTab
              projectId={activeProjectId}
              hasDocuments={(counts.documents ?? 0) > 0}
              writing={writing}
              onWriting={setWriting}
              onDecisions={() => setTab("adrs")}
              onDocuments={() => setTab("documents")}
            />
          </TabsContent>
          <TabsContent value="documents" className="mt-3">
            <DocumentsTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="adrs" className="mt-3">
            <AdrsTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="rules" className="mt-3">
            <RulesTab projectId={activeProjectId} />
          </TabsContent>
        </Tabs>
      ) : (
        <ProjectRequiredState messageKey="knowledge.empty.project" />
      )}
    </section>
  );
}
