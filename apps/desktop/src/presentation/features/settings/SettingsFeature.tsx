import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Input } from "@/presentation/components/ui/input";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { SettingsAgentsDefaultsSection } from "@/presentation/features/settings/SettingsAgentsDefaultsSection";
import { SettingsAppearanceSection } from "@/presentation/features/settings/SettingsAppearanceSection";
import { SettingsAttentionSection } from "@/presentation/features/settings/SettingsAttentionSection";
import { SettingsDeliveryGeneralSection } from "@/presentation/features/settings/SettingsDeliveryGeneralSection";
import { SettingsDeliveryLabelsSection } from "@/presentation/features/settings/SettingsDeliveryLabelsSection";
import { SettingsDevicesNotificationsSection } from "@/presentation/features/settings/SettingsDevicesNotificationsSection";
import { SettingsObservabilitySection } from "@/presentation/features/settings/SettingsObservabilitySection";
import { SettingsPermissionsVaultSection } from "@/presentation/features/settings/SettingsPermissionsVaultSection";
import { SettingsProjectGitSection } from "@/presentation/features/settings/SettingsProjectGitSection";
import { SettingsProvidersModelsSection } from "@/presentation/features/settings/SettingsProvidersModelsSection";
import { SettingsShortcutsSection } from "@/presentation/features/settings/SettingsShortcutsSection";
import { SettingsStageHooksSection } from "@/presentation/features/settings/SettingsStageHooksSection";
import { SettingsUpdatesSection } from "@/presentation/features/settings/SettingsUpdatesSection";
import { SettingsUsageQuotasSection } from "@/presentation/features/settings/SettingsUsageQuotasSection";
import {
  SETTINGS_GROUPS,
  SETTINGS_SECTIONS,
  type SettingsSectionId,
  settingsSectionsForGroup,
} from "@/presentation/features/settings/settingsCatalog";
import { cn } from "@/presentation/lib/cn";
import { shouldIgnoreSlashQuickSearch } from "@/presentation/lib/keyboardChord";

export function SettingsFeature() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const [activeSection, setActiveSection] = useState<SettingsSectionId>("appearance");
  const [search, setSearch] = useState("");
  const searchRef = useRef<HTMLInputElement>(null);

  const filteredSections = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) {
      return SETTINGS_SECTIONS;
    }
    return SETTINGS_SECTIONS.filter((section) => {
      const title = t(section.titleKey).toLowerCase();
      if (title.includes(q)) {
        return true;
      }
      return section.keywords.some((keyword) => keyword.toLowerCase().includes(q));
    });
  }, [search, t]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "/" || shouldIgnoreSlashQuickSearch(event)) {
        return;
      }
      event.preventDefault();
      searchRef.current?.focus();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    if (!filteredSections.some((section) => section.id === activeSection)) {
      setActiveSection(filteredSections[0]?.id ?? "appearance");
    }
  }, [activeSection, filteredSections]);

  return (
    <section
      className="mx-auto flex max-w-6xl flex-col gap-6 lg:flex-row"
      data-testid="settings-feature"
    >
      <aside className="w-full shrink-0 space-y-4 lg:w-64">
        <PanelHeader
          title={t("settings.section.title")}
          description={t("settings.section.subtitle")}
        />
        <Input
          ref={searchRef}
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          placeholder={t("settings.search.placeholder")}
          aria-label={t("settings.search.label")}
          data-testid="settings-search"
        />
        <nav className="space-y-4" aria-label={t("settings.groups.nav")}>
          {SETTINGS_GROUPS.map((group) => {
            const sections = settingsSectionsForGroup(group).filter((section) =>
              filteredSections.includes(section),
            );
            if (sections.length === 0) {
              return null;
            }
            return (
              <div key={group}>
                <p className="mb-1 px-2 text-[10px] font-semibold uppercase tracking-wider text-text-muted">
                  {t(`settings.groups.${group}`)}
                </p>
                <ul className="space-y-0.5">
                  {sections.map((section) => (
                    <li key={section.id}>
                      <button
                        type="button"
                        className={cn(
                          "w-full rounded-md px-2 py-1.5 text-left text-sm",
                          activeSection === section.id
                            ? "bg-accent-muted font-medium text-text-primary"
                            : "text-text-secondary hover:bg-surface-2 hover:text-text-primary",
                        )}
                        data-testid={`settings-nav-${section.id}`}
                        onClick={() => setActiveSection(section.id)}
                      >
                        {t(section.titleKey)}
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            );
          })}
        </nav>
      </aside>
      <div className="min-w-0 flex-1 space-y-6">
        {activeSection === "appearance" ? <SettingsAppearanceSection /> : null}
        {activeSection === "agentsDefaults" ? <SettingsAgentsDefaultsSection /> : null}
        {activeSection === "deliveryGeneral" ? <SettingsDeliveryGeneralSection /> : null}
        {activeSection === "deliveryLabels" ? <SettingsDeliveryLabelsSection /> : null}
        {activeSection === "attention" ? <SettingsAttentionSection /> : null}
        {activeSection === "devicesNotifications" ? <SettingsDevicesNotificationsSection /> : null}
        {activeSection === "providersModels" ? <SettingsProvidersModelsSection /> : null}
        {activeSection === "stageHooks" ? <SettingsStageHooksSection /> : null}
        {activeSection === "projectGit" ? (
          <SettingsProjectGitSection activeProjectId={activeProjectId} />
        ) : null}
        {activeSection === "permissionsVault" ? <SettingsPermissionsVaultSection /> : null}
        {activeSection === "usageQuotas" ? <SettingsUsageQuotasSection /> : null}
        {activeSection === "updates" ? <SettingsUpdatesSection /> : null}
        {activeSection === "shortcuts" ? <SettingsShortcutsSection /> : null}
        {activeSection === "observability" ? <SettingsObservabilitySection /> : null}
      </div>
    </section>
  );
}
