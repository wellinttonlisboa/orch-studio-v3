import { BookOpenIcon, LayoutPanelLeftIcon, TerminalIcon } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import {
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
} from "@/presentation/components/ui/command";

export type NewTerminalPaletteAction =
  | { type: "shell"; scope: "global" | "project" }
  | { type: "agent"; agentKind: string; scope: "global" | "project" }
  | { type: "journal" };

type OrchNewTerminalPaletteProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  agents: DetectedAgent[];
  canUseProjectScope: boolean;
  onSelect: (action: NewTerminalPaletteAction) => void;
};

export function OrchNewTerminalPalette({
  open,
  onOpenChange,
  agents,
  canUseProjectScope,
  onSelect,
}: OrchNewTerminalPaletteProps) {
  const { t } = useTranslation();
  const installed = useMemo(() => agents.filter((agent) => agent.installed), [agents]);

  return (
    <CommandDialog
      open={open}
      onOpenChange={onOpenChange}
      title={t("terminal.palette.title")}
      description={t("terminal.palette.description")}
    >
      <div data-testid="new-terminal-palette" className="contents">
        <CommandInput placeholder={t("terminal.palette.searchPlaceholder")} />
        <CommandList>
          <CommandEmpty>{t("terminal.palette.empty")}</CommandEmpty>
          <CommandGroup heading={t("terminal.palette.groupSessions")}>
            <CommandItem
              onSelect={() => {
                onSelect({ type: "shell", scope: "global" });
                onOpenChange(false);
              }}
            >
              <TerminalIcon />
              {t("terminal.palette.globalShell")}
            </CommandItem>
            {canUseProjectScope ? (
              <CommandItem
                onSelect={() => {
                  onSelect({ type: "shell", scope: "project" });
                  onOpenChange(false);
                }}
              >
                <LayoutPanelLeftIcon />
                {t("terminal.palette.projectShell")}
              </CommandItem>
            ) : null}
          </CommandGroup>
          {installed.length > 0 ? (
            <>
              <CommandSeparator />
              <CommandGroup heading={t("terminal.palette.groupAgents")}>
                {installed.map((agent) => (
                  <CommandItem
                    key={agent.kind}
                    onSelect={() => {
                      onSelect({
                        type: "agent",
                        agentKind: agent.kind,
                        scope: canUseProjectScope ? "project" : "global",
                      });
                      onOpenChange(false);
                    }}
                  >
                    <TerminalIcon />
                    {agent.displayName}
                  </CommandItem>
                ))}
              </CommandGroup>
            </>
          ) : null}
          <CommandSeparator />
          <CommandGroup heading={t("terminal.palette.groupNavigate")}>
            <CommandItem
              onSelect={() => {
                onSelect({ type: "journal" });
                onOpenChange(false);
              }}
            >
              <BookOpenIcon />
              {t("terminal.palette.openJournal")}
            </CommandItem>
          </CommandGroup>
        </CommandList>
      </div>
    </CommandDialog>
  );
}
