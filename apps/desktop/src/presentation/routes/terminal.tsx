import { createFileRoute } from "@tanstack/react-router";
import { TerminalPanel } from "@/presentation/components/TerminalPanel";

export const Route = createFileRoute("/terminal")({
  component: TerminalPage,
});

function TerminalPage() {
  return (
    <section className="mx-auto flex h-[calc(100vh-8rem)] max-w-5xl flex-col">
      <TerminalPanel />
    </section>
  );
}
