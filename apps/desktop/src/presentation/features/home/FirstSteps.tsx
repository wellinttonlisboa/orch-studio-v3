import { useNavigate } from "@tanstack/react-router";
import { BookOpen, Columns3, MessageSquare } from "lucide-react";
import { useTranslation } from "react-i18next";
import { HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectStartActionCard } from "@/presentation/features/projects/start/ProjectStartActionCard";

const STEPS = [
  { id: "talk", icon: MessageSquare, to: "/sessions" as const },
  { id: "card", icon: Columns3, to: "/board" as const },
  { id: "tell", icon: BookOpen, to: "/knowledge" as const },
];

/** What to do in a project: talk, create a card, or tell what matters. */
export function FirstSteps() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <HomeZone title={t("home.getStarted")} data-testid="home-first-steps">
      <div className="grid w-full grid-cols-3 gap-4">
        {STEPS.map(({ id, icon, to }) => (
          <ProjectStartActionCard
            key={id}
            icon={icon}
            variant="step"
            title={t(`home.steps.${id}.title`)}
            text={t(`home.steps.${id}.text`)}
            onSelect={() => void navigate({ to })}
            data-testid={`home-step-${id}`}
          />
        ))}
      </div>
    </HomeZone>
  );
}
