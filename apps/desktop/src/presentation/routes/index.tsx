import { createFileRoute } from "@tanstack/react-router";
import { HomeOverview } from "@/presentation/features/home/HomeOverview";

export const Route = createFileRoute("/")({
  component: OverviewPage,
});

function OverviewPage() {
  return <HomeOverview />;
}
