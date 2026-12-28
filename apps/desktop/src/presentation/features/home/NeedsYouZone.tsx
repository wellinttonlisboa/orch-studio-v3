import {
  CircleAlert,
  CircleCheck,
  CircleHelp,
  ClipboardCheck,
  type LucideIcon,
  Rocket,
} from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useProjects } from "@/application/useCases/useProjects";
import { Button } from "@/presentation/components/ui/button";
import { HomeQuiet } from "@/presentation/features/home/HomeQuiet";
import { HomeRow } from "@/presentation/features/home/HomeRow";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectMark } from "@/presentation/features/home/ProjectMark";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";
import { useFormats } from "@/presentation/hooks/useFormats";

type Look = { icon: LucideIcon; tone: string; action: "answer" | "review" | "error" | "release" };

const ASKS: Look = {
  icon: CircleHelp,
  tone: "text-status-blue bg-status-blue/12",
  action: "answer",
};
const REVIEW: Look = {
  icon: ClipboardCheck,
  tone: "text-status-amber bg-status-amber/12",
  action: "review",
};
const FAILED: Look = {
  icon: CircleAlert,
  tone: "text-status-rose bg-status-rose/12",
  action: "error",
};

const LOOKS: Record<string, Look> = {
  blocking_question: ASKS,
  agent_request: ASKS,
  failed_run: FAILED,
  failed_automation: FAILED,
  ready_to_release: {
    icon: Rocket,
    tone: "text-status-emerald bg-status-emerald/12",
    action: "release",
  },
};

/** Rows before the person asks for the others. */
const FEW = 5;

/** What stands still until the person does something, in every project. When
 * `silent`, nothing is not said. */
export function NeedsYouZone({ silent }: { silent: boolean }) {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const goTo = useOpenAttentionItem();
  const projects = useProjects().data;
  const feed = useAttentionFeed().data;
  const [all, setAll] = useState(false);
  const items = (feed ?? [])
    .filter((own) => own.acknowledgedAtUnixMs === null)
    .toSorted((left, right) => right.createdAtUnixMs - left.createdAtUnixMs);
  if (!feed || (silent && items.length === 0)) {
    return null;
  }
  return (
    <HomeZone title={t("home.needs.title")} count={items.length} data-testid="home-needs-you">
      {items.length === 0 ? (
        <HomeQuiet
          good
          icon={CircleCheck}
          title={t("home.needs.none")}
          text={t("home.needs.noneText")}
        />
      ) : (
        <HomeFrame>
          <ul>
            {items.slice(0, all ? undefined : FEW).map((item) => {
              const { icon: Icon, tone, action } = LOOKS[item.kind] ?? REVIEW;
              const project = projects?.find((own) => own.id === item.projectId);
              return (
                <HomeRow
                  key={item.id}
                  mark={
                    <span className={`grid size-8 shrink-0 place-items-center rounded-lg ${tone}`}>
                      <Icon className="size-4" aria-hidden />
                    </span>
                  }
                  title={item.title}
                  text={t(`settings.attention.kind.${item.kind}`, { defaultValue: item.kind })}
                >
                  <ProjectMark project={project} />
                  <span className="hidden w-24 shrink-0 text-xs text-text-muted sm:block">
                    {ago(item.createdAtUnixMs)}
                  </span>
                  <span className="flex w-24 shrink-0 justify-end">
                    <Button
                      size="sm"
                      variant="docked"
                      className="text-xs"
                      onClick={() => goTo(item)}
                    >
                      {t(`home.needs.action.${action}`)}
                    </Button>
                  </span>
                </HomeRow>
              );
            })}
          </ul>
          {!all && items.length > FEW ? (
            <Button
              size="sm"
              variant="ghost"
              className="w-full rounded-none border-t border-border-hairline text-xs"
              onClick={() => setAll(true)}
            >
              {t("usage.more", { count: items.length - FEW })}
            </Button>
          ) : null}
        </HomeFrame>
      )}
    </HomeZone>
  );
}
