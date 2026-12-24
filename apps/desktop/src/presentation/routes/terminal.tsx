import { createFileRoute } from "@tanstack/react-router";
import { TerminalView } from "@/presentation/features/terminal/TerminalView";

export const Route = createFileRoute("/terminal")({
  component: TerminalPage,
});

function TerminalPage() {
  return <TerminalView />;
}
