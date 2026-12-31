import { createFileRoute } from "@tanstack/react-router";
import { IdeCardListPanel } from "@/presentation/features/ide/IdeCardListPanel";

export const Route = createFileRoute("/workspaces")({
  component: WorkspacesPage,
});

function WorkspacesPage() {
  return <IdeCardListPanel standalone />;
}
