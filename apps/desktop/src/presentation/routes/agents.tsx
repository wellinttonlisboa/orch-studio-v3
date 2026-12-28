import { createFileRoute } from "@tanstack/react-router";
import { AgentsPanel } from "@/presentation/components/AgentsPanel";
import { AgentsZone } from "@/presentation/features/agent-updates/AgentsZone";
import { AgentProfilesFeature } from "@/presentation/features/agents/AgentProfilesFeature";

export const Route = createFileRoute("/agents")({
  component: AgentsPage,
});

function AgentsPage() {
  return (
    <div className="mx-auto max-w-6xl space-y-10">
      <AgentsZone />
      <AgentProfilesFeature />
      <AgentsPanel />
    </div>
  );
}
