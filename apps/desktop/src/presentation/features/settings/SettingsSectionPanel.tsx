import { useTranslation } from "react-i18next";
import { AgentsSettings } from "@/presentation/features/settings/AgentsSettings";
import { CodeHostSettings } from "@/presentation/features/settings/CodeHostSettings";
import { FoldersSettings } from "@/presentation/features/settings/FoldersSettings";
import { GitSettingsSection } from "@/presentation/features/settings/GitSettingsSection";
import { IssuesSettings } from "@/presentation/features/settings/IssuesSettings";
import { LabelsSettings } from "@/presentation/features/settings/LabelsSettings";
import { MemorySettings } from "@/presentation/features/settings/MemorySettings";
import { NewProjectsSettings } from "@/presentation/features/settings/NewProjectsSettings";
import { NoticesSettings } from "@/presentation/features/settings/NoticesSettings";
import { ProjectNotPrepared } from "@/presentation/features/settings/ProjectNotPrepared";
import { ProjectSettings } from "@/presentation/features/settings/ProjectSettings";
import { SettingsAppearanceSection } from "@/presentation/features/settings/SettingsAppearanceSection";
import { SettingsDevicesNotificationsSection } from "@/presentation/features/settings/SettingsDevicesNotificationsSection";
import { SettingsObservabilitySection } from "@/presentation/features/settings/SettingsObservabilitySection";
import { SettingsPermissionsVaultSection } from "@/presentation/features/settings/SettingsPermissionsVaultSection";
import { SettingsProvidersModelsSection } from "@/presentation/features/settings/SettingsProvidersModelsSection";
import { SettingsShortcutsSection } from "@/presentation/features/settings/SettingsShortcutsSection";
import { SettingsTerminalCommandSection } from "@/presentation/features/settings/SettingsTerminalCommandSection";
import { SettingsUpdatesSection } from "@/presentation/features/settings/SettingsUpdatesSection";
import { SettingsUsageQuotasSection } from "@/presentation/features/settings/SettingsUsageQuotasSection";
import { StageHooksSettings } from "@/presentation/features/settings/StageHooksSettings";
import type { SettingsSection } from "@/presentation/features/settings/settingsCatalog";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { VerificationsSettings } from "@/presentation/features/settings/VerificationsSettings";

/** These ask for nothing in the folder of the project. */
const PERSONAL: readonly SettingsSection["id"][] = ["project", "notices", "memory", "codeHost"];

type SettingsSectionPanelProps = { section: SettingsSection; level: SettingsLevel };

/** A section of the settings, in a project or in general. */
export function SettingsSectionPanel({ section, level }: SettingsSectionPanelProps) {
  const { t } = useTranslation();
  const isProject = level.projectId !== null;
  const title = t(`settings.sections.${section.id}`);
  const follows = section.prefixes.length > 0;
  const text =
    section.id === "project"
      ? t("settings.project.text")
      : follows
        ? t(isProject ? "settings.text.project" : "settings.text.general")
        : t(`settings.text.${section.id}`);
  return (
    <div className="space-y-5">
      {section.titled ? null : (
        <header className="space-y-0.5">
          <h2 className="text-base font-semibold">
            {isProject && section.id !== "project"
              ? t("settings.titleIn", { title, project: level.projectName })
              : title}
          </h2>
          <p className="text-sm text-text-secondary">{text}</p>
        </header>
      )}
      {level.prepared || PERSONAL.includes(section.id) ? null : <ProjectNotPrepared />}
      <Panel id={section.id} level={level} />
    </div>
  );
}

function Panel({ id, level }: { id: SettingsSection["id"]; level: SettingsLevel }) {
  switch (id) {
    case "project":
      return <ProjectSettings level={level} />;
    case "newProjects":
      return <NewProjectsSettings level={level} />;
    case "agents":
      return <AgentsSettings level={level} />;
    case "memory":
      return <MemorySettings level={level} />;
    case "git":
      return <GitSettingsSection level={level} />;
    case "issues":
      return level.projectId === null ? null : (
        <IssuesSettings level={level} projectId={level.projectId} />
      );
    case "codeHost":
      return level.projectId === null ? null : (
        <CodeHostSettings level={level} projectId={level.projectId} />
      );
    case "verifications":
      return level.projectId === null ? null : (
        <VerificationsSettings projectId={level.projectId} prepared={level.prepared} />
      );
    case "stageHooks":
      return <StageHooksSettings level={level} />;
    case "labels":
      return <LabelsSettings level={level} />;
    case "notices":
      return <NoticesSettings level={level} />;
    case "folders":
      return level.projectId === null ? null : (
        <FoldersSettings projectId={level.projectId} prepared={level.prepared} />
      );
    case "appearance":
      return <SettingsAppearanceSection />;
    case "usage":
      return <SettingsUsageQuotasSection />;
    case "permissionsVault":
      return <SettingsPermissionsVaultSection />;
    case "clisModels":
      return <SettingsProvidersModelsSection />;
    case "terminalShortcuts":
      return (
        <>
          <SettingsTerminalCommandSection />
          <SettingsShortcutsSection />
        </>
      );
    case "devices":
      return <SettingsDevicesNotificationsSection />;
    case "updatesSupport":
      return (
        <>
          <SettingsUpdatesSection />
          <SettingsObservabilitySection />
        </>
      );
  }
}
