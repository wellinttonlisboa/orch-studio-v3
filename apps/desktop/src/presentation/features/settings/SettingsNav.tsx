import { Link } from "@tanstack/react-router";
import { Fragment } from "react";
import { useTranslation } from "react-i18next";
import { useProjectOverrides } from "@/application/useCases/settings/useProjectOverrides";
import { countChoices } from "@/domain/settings/projectOverrides";
import {
  type SettingsSectionId,
  sectionsOf,
} from "@/presentation/features/settings/settingsCatalog";
import type { SettingsLevel, SettingsScope } from "@/presentation/features/settings/settingsLevel";
import { cn } from "@/presentation/lib/cn";

type SettingsNavProps = {
  scope: SettingsScope;
  level: SettingsLevel;
  section: SettingsSectionId;
};

/** Sections of the level in sight. In a project, each one tells how many choices are its own. */
export function SettingsNav({ scope, level, section }: SettingsNavProps) {
  const { t } = useTranslation();
  const project = useProjectOverrides().data?.find((own) => own.projectId === level.projectId);
  const sections = sectionsOf(scope);
  return (
    <nav aria-label={t("settings.nav")}>
      <ul className="space-y-0.5">
        {sections.map((own, index) => {
          const choices = countChoices(project, own.prefixes);
          // What only exists in general comes apart.
          const apart =
            index > 0 &&
            !own.scopes.includes("project") &&
            sections[index - 1]?.scopes.includes("project");
          return (
            <Fragment key={own.id}>
              {apart ? <li aria-hidden className="mx-1 my-2.5 h-px bg-border-hairline" /> : null}
              <li>
                <Link
                  to="/settings"
                  search={{ scope, section: own.id }}
                  aria-current={own.id === section ? "page" : undefined}
                  data-testid={`settings-nav-${own.id}`}
                  className={cn(
                    "flex h-8 items-center justify-between gap-2 rounded-lg px-2.5 text-sm",
                    own.id === section
                      ? "bg-surface-interactive font-medium text-text-primary"
                      : "text-text-secondary hover:bg-surface-interactive/60 hover:text-text-primary",
                  )}
                >
                  {t(`settings.sections.${own.id}`)}
                  {choices > 0 ? (
                    <span className="grid h-[18px] min-w-[18px] place-items-center rounded-full bg-accent-brand/25 px-1 text-xs text-accent-brand-bright">
                      <span aria-hidden>{choices}</span>
                      <span className="sr-only">
                        {t("settings.ownChoices", { count: choices })}
                      </span>
                    </span>
                  ) : null}
                </Link>
              </li>
            </Fragment>
          );
        })}
      </ul>
    </nav>
  );
}
