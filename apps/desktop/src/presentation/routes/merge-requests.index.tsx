import { createFileRoute } from "@tanstack/react-router";
import { MergeRequestsFeature } from "@/presentation/features/merge-requests/MergeRequestsFeature";

export const Route = createFileRoute("/merge-requests/")({ component: MergeRequestsFeature });
