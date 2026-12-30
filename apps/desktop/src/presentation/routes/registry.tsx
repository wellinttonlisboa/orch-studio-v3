import { createFileRoute } from "@tanstack/react-router";
import { RegistryFeature } from "@/presentation/features/registry/RegistryFeature";

export const Route = createFileRoute("/registry")({
  component: RegistryPage,
});

function RegistryPage() {
  return <RegistryFeature />;
}
