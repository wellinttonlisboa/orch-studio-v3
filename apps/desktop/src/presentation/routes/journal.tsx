import { createFileRoute } from "@tanstack/react-router";
import { JournalFeature } from "@/presentation/features/journal/JournalFeature";

export const Route = createFileRoute("/journal")({ component: JournalFeature });
