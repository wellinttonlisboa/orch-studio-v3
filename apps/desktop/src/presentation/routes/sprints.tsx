import { createFileRoute } from "@tanstack/react-router";
import { SprintsFeature } from "@/presentation/features/sprints/SprintsFeature";

export const Route = createFileRoute("/sprints")({
  component: SprintsPage,
});

function SprintsPage() {
  return <SprintsFeature />;
}
