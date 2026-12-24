import { createFileRoute } from "@tanstack/react-router";
import { ChangesPanel } from "@/presentation/components/ChangesPanel";

export const Route = createFileRoute("/changes")({
  component: ChangesPage,
});

function ChangesPage() {
  return (
    <section className="mx-auto max-w-4xl">
      <ChangesPanel />
    </section>
  );
}
