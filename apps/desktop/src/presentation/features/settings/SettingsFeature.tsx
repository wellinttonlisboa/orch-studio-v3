import { useNavigate } from "@tanstack/react-router";
import { Search } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { Input } from "@/presentation/components/ui/input";
import { Kbd } from "@/presentation/components/ui/kbd";
import { Segmented } from "@/presentation/components/ui/segmented";
import { HighlightedSetting } from "@/presentation/features/settings/highlightedSetting";
import { SettingsNav } from "@/presentation/features/settings/SettingsNav";
import { SettingsSearchResults } from "@/presentation/features/settings/SettingsSearchResults";
import { SettingsSectionPanel } from "@/presentation/features/settings/SettingsSectionPanel";
import { sectionsOf } from "@/presentation/features/settings/settingsCatalog";
import type { SettingsLevel, SettingsScope } from "@/presentation/features/settings/settingsLevel";
import { shouldIgnoreSlashQuickSearch } from "@/presentation/lib/keyboardChord";

export type SettingsPlace = {
  scope?: SettingsScope;
  section?: string;
  /** Setting to show, as the search found it. */
  setting?: string;
};

/** Settings of the project in use, and the general ones that it follows. */
export function SettingsFeature({ place }: { place: SettingsPlace }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { activeProject, projectsQuery } = useActiveProject();
  const hub = useProjectsHub().data?.find((own) => own.id === activeProject?.id);
  const [query, setQuery] = useState("");
  const search = useRef<HTMLInputElement>(null);

  const scope: SettingsScope = activeProject ? (place.scope ?? "project") : "general";
  const level: SettingsLevel =
    scope === "project" && activeProject
      ? {
          projectId: activeProject.id,
          projectName: activeProject.displayName,
          // While the answer is on its way, nothing says otherwise.
          prepared: hub?.layout.initialized ?? true,
        }
      : { projectId: null, projectName: "", prepared: true };
  const sections = sectionsOf(scope);
  const section = sections.find((own) => own.id === place.section) ?? sections[0];

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "/" || shouldIgnoreSlashQuickSearch(event)) {
        return;
      }
      event.preventDefault();
      search.current?.focus();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  // The general settings must not show up, even for a moment, for who has a project open.
  if (projectsQuery.isPending) {
    return <p className="text-sm text-text-secondary">{t("settings.loading")}</p>;
  }

  return (
    <section className="w-full max-w-[1134px] space-y-4" data-testid="settings-feature">
      <header className="flex flex-wrap items-center gap-3">
        <h1 className="text-lg font-semibold">{t("settings.section.title")}</h1>
        {activeProject ? (
          <Segmented<SettingsScope>
            label={t("settings.scope.label")}
            options={[
              { value: "project", label: activeProject.displayName },
              { value: "general", label: t("settings.scope.general") },
            ]}
            value={scope}
            onChange={(next) =>
              void navigate({ to: "/settings", search: { scope: next, section: section?.id } })
            }
            data-testid="settings-scope"
          />
        ) : null}
      </header>
      <div className="flex flex-col gap-x-7 gap-y-5 lg:flex-row">
        <aside className="w-full shrink-0 space-y-3 lg:w-[226px]">
          <div className="relative">
            <Search
              className="absolute top-1/2 left-3 size-3.5 -translate-y-1/2 text-text-muted"
              aria-hidden
            />
            <Input
              ref={search}
              className="pr-9 pl-8"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={(event) => event.key === "Escape" && setQuery("")}
              placeholder={t("settings.search.placeholder")}
              aria-label={t("settings.search.label")}
              data-testid="settings-search"
            />
            <Kbd className="absolute top-1/2 right-2.5 -translate-y-1/2" aria-hidden>
              /
            </Kbd>
          </div>
          {query.trim() ? (
            <SettingsSearchResults
              query={query}
              projectName={activeProject?.displayName ?? null}
              onOpen={() => setQuery("")}
            />
          ) : section ? (
            <SettingsNav scope={scope} level={level} section={section.id} />
          ) : null}
        </aside>
        <div className="min-w-0 max-w-[880px] flex-1">
          {section ? (
            <HighlightedSetting.Provider value={place.setting ?? null}>
              <SettingsSectionPanel
                key={`${level.projectId}-${section.id}`}
                section={section}
                level={level}
              />
            </HighlightedSetting.Provider>
          ) : null}
        </div>
      </div>
    </section>
  );
}
