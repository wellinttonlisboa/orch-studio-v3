import { createFileRoute } from "@tanstack/react-router";
import { InitiativeDetail } from "@/presentation/features/initiative/InitiativeDetail";

export const Route = createFileRoute("/initiatives/$initiativeId")({
  component: InitiativePage,
});

function InitiativePage() {
  const { initiativeId } = Route.useParams();
  return <InitiativeDetail initiativeId={initiativeId} />;
}
