import { Link } from "@tanstack/react-router";
import { BookOpen, Columns3, type LucideIcon, MessageSquare } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { HomeRow } from "@/presentation/features/home/HomeRow";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";

const STEPS: { id: string; icon: LucideIcon; to: "/sessions" | "/board" | "/knowledge" }[] = [
  { id: "talk", icon: MessageSquare, to: "/sessions" },
  { id: "card", icon: Columns3, to: "/board" },
  { id: "tell", icon: BookOpen, to: "/knowledge" },
];

/** What to do in a project where nothing was done yet. */
export function FirstSteps() {
  const { t } = useTranslation();
  return (
    <HomeZone title={t("home.steps.title")} data-testid="home-first-steps">
      <HomeFrame>
        <ul>
          {STEPS.map(({ id, icon: Icon, to }) => (
            <HomeRow
              key={id}
              mark={
                <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright">
                  <Icon className="size-4" aria-hidden />
                </span>
              }
              title={t(`home.steps.${id}.title`)}
              text={t(`home.steps.${id}.text`)}
            >
              <Button asChild size="sm" variant="docked" className="shrink-0 text-xs">
                <Link to={to}>{t(`home.steps.${id}.action`)}</Link>
              </Button>
            </HomeRow>
          ))}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
