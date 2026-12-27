import { createFileRoute } from "@tanstack/react-router";
import { IssuesFeature } from "@/presentation/features/issues/IssuesFeature";

export const Route = createFileRoute("/issues")({ component: IssuesFeature });
