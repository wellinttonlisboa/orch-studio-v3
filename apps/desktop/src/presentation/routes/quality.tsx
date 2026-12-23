import { createFileRoute } from "@tanstack/react-router";
import { QualityFeature } from "@/presentation/features/quality/QualityFeature";

export const Route = createFileRoute("/quality")({
  component: QualityPage,
});

function QualityPage() {
  return <QualityFeature />;
}
