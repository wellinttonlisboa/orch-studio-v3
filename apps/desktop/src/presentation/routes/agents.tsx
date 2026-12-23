import { createFileRoute } from "@tanstack/react-router";
import { AgentsPanel } from "@/presentation/components/AgentsPanel";

export const Route = createFileRoute("/agents")({
  component: AgentsPage,
});

function AgentsPage() {
  return (
    <div className="mx-auto max-w-6xl">
      <AgentsPanel />
    </div>
  );
}
