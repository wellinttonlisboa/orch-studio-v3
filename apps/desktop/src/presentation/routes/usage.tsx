import { createFileRoute } from "@tanstack/react-router";
import { UsageFeature } from "@/presentation/features/usage/UsageFeature";

export const Route = createFileRoute("/usage")({ component: UsageFeature });
