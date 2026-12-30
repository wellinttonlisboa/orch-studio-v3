import { createFileRoute } from "@tanstack/react-router";
import { MissionControl } from "@/presentation/features/mission-control/MissionControl";

export const Route = createFileRoute("/mission-control")({
  component: MissionControl,
});
