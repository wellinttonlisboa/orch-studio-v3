import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { Badge } from "@/presentation/components/ui/badge";
import { findSettings } from "@/presentation/features/settings/settingsCatalog";
import type { SettingsScope } from "@/presentation/features/settings/settingsLevel";

type SettingsSearchResultsProps = {
  query: string;
  /** Name of the project in use, if there is one. */
  projectName: string | null;
  onOpen: () => void;
};

/** Settings of the project and of the general level. A click goes to the row. */
export function SettingsSearchResults({ query, projectName, onOpen }: SettingsSearchResultsProps) {
  const { t } = useTranslation();
  const scopes: SettingsScope[] = projectName === null ? ["general"] : ["project", "general"];
  const found = findSettings(query, scopes, t);
  if (found.length === 0) {
    return (
      <p className="px-2.5 text-sm text-text-secondary" role="status">
        {t("settings.search.none")}
      </p>
    );
  }
  return (
    <ul className="space-y-0.5" data-testid="settings-search-results">
      {found.map(({ scope, section, entry }) => (
        <li key={`${scope}-${section}-${entry?.id ?? ""}`}>
          <Link
            to="/settings"
            search={{ scope, section, setting: entry?.id }}
            onClick={onOpen}
            className="flex items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 hover:bg-surface-interactive"
          >
            <span className="min-w-0">
              <span className="block text-sm">
                {t(entry?.titleKey ?? `settings.sections.${section}`)}
              </span>
              {entry ? (
                <span className="block text-xs text-text-secondary">
                  {t(`settings.sections.${section}`)}
                </span>
              ) : null}
            </span>
            <Badge variant="outline" className="max-w-24 shrink-0 justify-start">
              <span className="truncate">
                {scope === "project" ? projectName : t("settings.scope.general")}
              </span>
            </Badge>
          </Link>
        </li>
      ))}
    </ul>
  );
}
