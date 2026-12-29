import { CircleCheck } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import { useProjects } from "@/application/useCases/useProjects";
import { RowsEnd } from "@/presentation/components/RowsEnd";
import { Button } from "@/presentation/components/ui/button";
import { HomeQuiet } from "@/presentation/features/home/HomeQuiet";
import { HomeRow } from "@/presentation/features/home/HomeRow";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { FIRST_ROWS, MORE_ROWS, ROWS_END } from "@/presentation/features/home/homeRows";
import { ProjectMark } from "@/presentation/features/home/ProjectMark";
import { lookOf } from "@/presentation/features/notifications/attentionLook";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useMoreRows } from "@/presentation/hooks/useMoreRows";

/** What stands still until the person does something. `projectId` keeps only that
 * project. When `silent`, nothing is not said. */
export function NeedsYouZone({ silent, projectId }: { silent: boolean; projectId?: string }) {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const goTo = useOpenAttentionItem();
  const projects = useProjects().data;
  const feed = useAttentionFeed().data;
  const items = (feed ?? [])
    .filter((own) => own.acknowledgedAtUnixMs === null)
    .filter((own) => !projectId || own.projectId === projectId)
    .toSorted((left, right) => right.createdAtUnixMs - left.createdAtUnixMs);
  const more = useMoreRows(items.length, FIRST_ROWS, MORE_ROWS);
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
            {items.slice(0, more.shown).map((item) => {
              const { icon: Icon, tone, action } = lookOf(item);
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
          <RowsEnd {...more} className={ROWS_END} />
        </HomeFrame>
      )}
    </HomeZone>
  );
}
