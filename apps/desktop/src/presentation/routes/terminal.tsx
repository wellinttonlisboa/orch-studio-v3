import { createFileRoute } from "@tanstack/react-router";
import { TerminalView } from "@/presentation/features/terminal/TerminalView";

export const Route = createFileRoute("/terminal")({
  component: TerminalPage,
});

function TerminalPage() {
  return (
    <div
      className="-mx-4 -mb-4 flex min-h-[calc(100dvh-7.5rem)] min-w-0 flex-1 flex-col md:-mx-6 md:-mb-6"
      data-testid="terminal-page-shell"
    >
      <TerminalView />
    </div>
  );
}
