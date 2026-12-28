import { Link } from "@tanstack/react-router";
import { BookOpen, Columns3, type LucideIcon, MessageSquare } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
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
      <div className="grid gap-3 lg:grid-cols-3">
        {STEPS.map(({ id, icon: Icon, to }) => (
          <HomeFrame key={id} className="flex items-center gap-3 px-4 py-3.5">
            <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright">
              <Icon className="size-4" aria-hidden />
            </span>
            <div className="min-w-0 flex-1">
              <h3 className="text-[13px] font-semibold">{t(`home.steps.${id}.title`)}</h3>
              <p className="text-xs text-text-muted">{t(`home.steps.${id}.text`)}</p>
            </div>
            <Button asChild size="sm" variant="docked" className="text-xs">
              <Link to={to}>{t(`home.steps.${id}.action`)}</Link>
            </Button>
          </HomeFrame>
        ))}
      </div>
    </HomeZone>
  );
}
