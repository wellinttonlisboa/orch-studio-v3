import { createFileRoute } from "@tanstack/react-router";
import { AutomationsFeature } from "@/presentation/features/automations/AutomationsFeature";

type AutomationsSearch = {
  /** Opens in the routines of every project. */
  allRoutines?: true;
};

export const Route = createFileRoute("/automations")({
  validateSearch: (search: Record<string, unknown>): AutomationsSearch =>
    search.allRoutines === true ? { allRoutines: true } : {},
  component: AutomationsPage,
});

function AutomationsPage() {
  const { allRoutines = false } = Route.useSearch();
  return <AutomationsFeature key={String(allRoutines)} allRoutines={allRoutines} />;
}
