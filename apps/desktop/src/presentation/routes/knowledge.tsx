import { createFileRoute } from "@tanstack/react-router";
import { KnowledgeFeature } from "@/presentation/features/knowledge/KnowledgeFeature";

export const Route = createFileRoute("/knowledge")({
  component: KnowledgePage,
});

function KnowledgePage() {
  return <KnowledgeFeature />;
}
