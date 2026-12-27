import { createFileRoute } from "@tanstack/react-router";
import {
  SettingsFeature,
  type SettingsPlace,
} from "@/presentation/features/settings/SettingsFeature";

const text = (value: unknown) => (typeof value === "string" ? value : undefined);

export const Route = createFileRoute("/settings")({
  validateSearch: (search: Record<string, unknown>): SettingsPlace => ({
    scope: search.scope === "general" || search.scope === "project" ? search.scope : undefined,
    section: text(search.section),
    setting: text(search.setting),
  }),
  component: SettingsPage,
});

function SettingsPage() {
  return <SettingsFeature place={Route.useSearch()} />;
}
