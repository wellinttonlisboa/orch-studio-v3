import { createFileRoute } from "@tanstack/react-router";
import { McpFeature } from "@/presentation/features/mcp/McpFeature";

export const Route = createFileRoute("/mcp")({
  component: McpPage,
});

function McpPage() {
  return <McpFeature />;
}
