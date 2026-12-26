import { createFileRoute } from "@tanstack/react-router";
import { VaultFeature } from "@/presentation/features/vault/VaultFeature";

export const Route = createFileRoute("/vault")({
  component: VaultPage,
});

function VaultPage() {
  return <VaultFeature />;
}
