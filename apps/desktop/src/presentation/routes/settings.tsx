import { createFileRoute } from "@tanstack/react-router";
import { SettingsFeature } from "@/presentation/features/settings/SettingsFeature";

export const Route = createFileRoute("/settings")({
  component: SettingsPage,
});

function SettingsPage() {
  return <SettingsFeature />;
}
