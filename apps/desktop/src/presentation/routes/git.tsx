import { createFileRoute } from "@tanstack/react-router";
import { ChangesPanel } from "@/presentation/components/ChangesPanel";

export const Route = createFileRoute("/git")({
  component: GitPage,
});

function GitPage() {
  return (
    <section className="mx-auto max-w-4xl">
      <ChangesPanel />
    </section>
  );
}
