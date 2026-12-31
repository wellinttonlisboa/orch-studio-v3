import type { TFunction } from "i18next";
import type { ShellTab } from "@/domain/ide/shellTab";

const PAGE_LABELS: Record<string, string> = {
  "/projects": "nav.projects",
  "/changes": "nav.git",
  "/issues": "nav.issues",
  "/merge-requests": "nav.mergeRequests",
  "/journal": "nav.journal",
  "/usage": "nav.usage",
  "/skills": "nav.skills",
  "/quality": "nav.quality",
  "/sprints": "nav.sprints",
  "/agents": "nav.agents",
  "/sessions": "nav.sessions",
  "/mcp": "nav.mcp",
  "/vault": "nav.vault",
  "/automations": "nav.automations",
  "/doctor": "nav.doctor",
};

/** Visible name of an editor tab. */
export function shellTabLabel(
  tab: ShellTab,
  t: TFunction,
  extras: { project: string; card: string; files: number },
): string {
  switch (tab.kind) {
    case "overview":
      return t("nav.home");
    case "missionControl":
      return t("nav.mission-control");
    case "needsYou":
      return t("nav.needsYou");
    case "registry":
      return t("nav.registry");
    case "initiatives":
      return t("nav.initiatives");
    case "initiative":
      return t("ide.tab.initiative");
    case "knowledge":
      return t("ide.rail.knowledge");
    case "board":
      return t("ide.tab.board", { project: extras.project });
    case "agent":
      return t("ide.tab.agent", { id: extras.card });
    case "journey":
      return t("ide.tab.journey", { id: extras.card });
    case "diff":
      return t("ide.tab.diffFiles", { count: extras.files });
    case "terminal":
      return t("ide.tab.terminal");
    case "file":
      return tab.path?.split("/").at(-1) ?? t("ide.tab.file");
    case "settings":
      return t("nav.settings");
    default: {
      const path = tab.href.split("?")[0] ?? tab.href;
      const key = PAGE_LABELS[path];
      return key ? t(key) : path.replace(/^\//, "") || t("nav.home");
    }
  }
}
