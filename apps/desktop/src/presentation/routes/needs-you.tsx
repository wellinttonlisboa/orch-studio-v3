import { createFileRoute } from "@tanstack/react-router";
import { NeedsYouPage } from "@/presentation/features/needs-you/NeedsYouPage";

export const Route = createFileRoute("/needs-you")({
  component: NeedsYouPage,
});
