import { useState } from "react";
import { useTranslation } from "react-i18next";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { McpConnectedTab } from "@/presentation/features/mcp/McpConnectedTab";
import { McpExposeKnowledgeTab } from "@/presentation/features/mcp/McpExposeKnowledgeTab";

export function McpFeature() {
  const { t } = useTranslation();
  const [tab, setTab] = useState("connected");

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <PanelHeader title={t("mcp.section.title")} description={t("mcp.section.subtitle")} />
      <Tabs value={tab} onValueChange={setTab}>
        <TabsList>
          <TabsTrigger value="connected">{t("mcp.tab.connected")}</TabsTrigger>
          <TabsTrigger value="expose">{t("mcp.tab.expose")}</TabsTrigger>
        </TabsList>
        <TabsContent value="connected" className="mt-4">
          <McpConnectedTab />
        </TabsContent>
        <TabsContent value="expose" className="mt-4">
          <McpExposeKnowledgeTab />
        </TabsContent>
      </Tabs>
    </section>
  );
}
