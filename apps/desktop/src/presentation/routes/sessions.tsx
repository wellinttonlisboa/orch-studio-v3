import { createFileRoute } from "@tanstack/react-router";
import { SessionsFeature } from "@/presentation/features/sessions/SessionsFeature";

export const Route = createFileRoute("/sessions")({
  component: SessionsPage,
});

function SessionsPage() {
  return (
    <section className="mx-auto max-w-6xl">
      <SessionsFeature />
    </section>
  );
}
