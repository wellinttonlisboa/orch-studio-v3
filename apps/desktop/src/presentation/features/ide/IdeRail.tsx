import { useTranslation } from "react-i18next";
import { useHasProject } from "@/application/useCases/useHasProject";
import { IDE_RAIL_ITEMS, IDE_RAIL_SETTINGS } from "@/domain/navigation/ideRailConfig";
import { IdeNeedsYouButton } from "@/presentation/features/ide/IdeNeedsYouButton";
import { IdeOverflowMenu } from "@/presentation/features/ide/IdeOverflowMenu";
import { IdeRailButton } from "@/presentation/features/ide/IdeRailButton";

export function IdeRail() {
  const { t } = useTranslation();
  const hasProject = useHasProject();

  return (
    <nav
      className="relative flex w-rail shrink-0 flex-col items-center justify-between bg-surface-frame py-1.5 pb-2 after:absolute after:top-2 after:right-0 after:bottom-2 after:w-px after:bg-border-hairline"
      aria-label={t("app.title")}
      data-testid="app-sidebar"
    >
      <div className="flex w-full flex-col items-center gap-1" data-testid="sidebar-nav-scroll">
        {IDE_RAIL_ITEMS.map((item) => {
          if (item.id === "needsYou") {
            return <IdeNeedsYouButton key={item.id} />;
          }
          if (item.id === "board" && !hasProject) {
            return null;
          }
          const navId =
            item.id === "overview"
              ? "overview"
              : item.id === "workspaces"
                ? "workspaces"
                : item.id === "docs"
                  ? "knowledge"
                  : item.id;
          return (
            <IdeRailButton
              key={item.id}
              to={item.to}
              label={t(item.labelKey)}
              icon={item.icon}
              testId={`sidebar-nav-${navId}`}
            />
          );
        })}
        <IdeOverflowMenu />
      </div>
      <IdeRailButton
        to={IDE_RAIL_SETTINGS.to}
        label={t(IDE_RAIL_SETTINGS.labelKey)}
        icon={IDE_RAIL_SETTINGS.icon}
        testId="sidebar-nav-settings"
      />
    </nav>
  );
}
