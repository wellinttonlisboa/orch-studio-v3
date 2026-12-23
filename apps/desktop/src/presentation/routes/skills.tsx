import { createFileRoute } from "@tanstack/react-router";
import { SkillsFeature } from "@/presentation/features/skills/SkillsFeature";

export const Route = createFileRoute("/skills")({
  component: SkillsPage,
});

function SkillsPage() {
  return <SkillsFeature />;
}
