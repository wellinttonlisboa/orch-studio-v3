import { createFileRoute } from "@tanstack/react-router";
import { AutomationsFeature } from "@/presentation/features/automations/AutomationsFeature";

export const Route = createFileRoute("/automations")({
  component: AutomationsPage,
});

function AutomationsPage() {
  return <AutomationsFeature />;
}
