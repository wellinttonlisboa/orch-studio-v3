import { useNavigate } from "@tanstack/react-router";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Search } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useAttentionSettings } from "@/application/useCases/settings/useAttentionSettings";
import { useExportSupportBundle } from "@/application/useCases/settings/useExportSupportBundle";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useRescanAgents } from "@/application/useCases/useDetectedAgents";
import { useHasProject } from "@/application/useCases/useHasProject";
import { useSyncAgentRules } from "@/application/useCases/useSyncAgentRules";
import { navItemsFor } from "@/domain/navigation/sidebarNavConfig";
import { iconOf, type ProjectIcon } from "@/domain/project/projectIcon";
import type { WorkspaceSearchHit } from "@/domain/read_model/workspaceSearchHit";
import {
  type CommandPaletteMode,
  useCommandPalette,
} from "@/presentation/components/commandPaletteContext";
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
} from "@/presentation/components/ui/command";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import {
  DEFAULT_SHORTCUT_CHORDS,
  formatChordLabel,
  keyboardEventMatchesChord,
  shouldIgnoreGlobalShortcut,
} from "@/presentation/lib/keyboardChord";
import { resolveTheme, type ThemePreference, useUiStore } from "@/stores/uiStore";

const SEARCH_DEBOUNCE_MS = 250;
const SEARCH_MIN_CHARS = 2;
const VIRTUALIZE_MIN_ITEMS = 24;

type PaletteRow =
  | {
      kind: "action";
      id: string;
      label: string;
      hint?: string;
      icon?: ProjectIcon;
      run: () => void;
    }
  | { kind: "heading"; id: string; label: string };

function chordForAction(actionId: string, bindings: Record<string, string> | undefined): string {
  return bindings?.[actionId]?.trim() || DEFAULT_SHORTCUT_CHORDS[actionId] || "";
}

export function CommandPaletteTrigger() {
  const { t } = useTranslation();
  const { togglePalette } = useCommandPalette();
  const attention = useAttentionSettings();
  const chord = chordForAction("command_palette", attention.data?.shortcutBindings);
  const shortcutLabel = formatChordLabel(chord) || "⌘K";

  return (
    <button
      type="button"
      className="hidden h-[30px] w-[min(24rem,32vw)] items-center gap-2.5 rounded-[9px] border border-border-hairline bg-surface-docked px-2.5 text-[13px] text-text-muted hover:border-border-subtle hover:text-text-secondary sm:flex"
      aria-label={t("commandPalette.trigger", { shortcut: shortcutLabel })}
      data-testid="command-palette-trigger"
      onClick={() => togglePalette("default")}
    >
      <Search className="size-3.5 shrink-0" aria-hidden />
      <span className="flex-1 truncate text-left">{t("commandPalette.placeholder")}</span>
      <kbd className="rounded-[5px] border border-border-subtle px-1.5 font-sans text-[11px]">
        {shortcutLabel}
      </kbd>
    </button>
  );
}

export function CommandPalette() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { openHere: openTerminal } = useBottomTerminals();
  const { readModel } = useGateways();
  const { open, mode, setOpen, togglePalette, openPalette } = useCommandPalette();
  const [query, setQuery] = useState("");
  const [searchHits, setSearchHits] = useState<WorkspaceSearchHit[]>([]);
  const [searching, setSearching] = useState(false);
  const attentionQuery = useAttentionSettings();
  const bindings = attentionQuery.data?.shortcutBindings;

  const activeProjectId = useUiStore((s) => s.activeProjectId);
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const { projectsQuery } = useActiveProject();
  const hasProject = useHasProject();
  const rescan = useRescanAgents();
  const syncRules = useSyncAgentRules();
  const exportBundle = useExportSupportBundle();

  const closePalette = useCallback(() => {
    setOpen(false);
    setQuery("");
    setSearchHits([]);
  }, [setOpen]);

  const navigateSearchHit = useCallback(
    (hit: WorkspaceSearchHit) => {
      if (hit.projectId !== activeProjectId) {
        setActiveProjectId(hit.projectId);
      }
      switch (hit.kind) {
        case "card":
          navigate({ to: "/board" });
          break;
        case "sprint":
          navigate({ to: "/sprints" });
          break;
        case "skill":
          navigate({ to: "/skills" });
          break;
        case "knowledge":
          navigate({ to: "/knowledge" });
          break;
        default:
          navigate({ to: "/knowledge" });
      }
      closePalette();
    },
    [activeProjectId, closePalette, navigate, setActiveProjectId],
  );

  const runAction = useCallback(
    (run: () => void) => {
      run();
      closePalette();
    },
    [closePalette],
  );

  const defaultActions = useMemo((): PaletteRow[] => {
    const nav: PaletteRow[] = [
      ...navItemsFor(hasProject).map((item) => ({
        kind: "action" as const,
        id: `nav-${item.id}`,
        label: t(item.labelKey),
        run: () => navigate({ to: item.to }),
      })),
      {
        kind: "action",
        id: "nav-initiatives",
        label: t("nav.initiatives"),
        run: () => navigate({ to: "/initiatives" }),
      },
    ];
    const ofProject: PaletteRow[] = [
      {
        kind: "action",
        id: "switch-project",
        label: t("commandPalette.action.switchProject"),
        hint: formatChordLabel(chordForAction("project_switcher", bindings)),
        run: () => openPalette("projectSwitcher"),
      },
      {
        kind: "action",
        id: "new-card",
        label: t("commandPalette.action.newCard"),
        hint: formatChordLabel(chordForAction("new_card", bindings)),
        run: () => {
          navigate({ to: "/board" });
          window.setTimeout(() => {
            document
              .querySelector<HTMLInputElement>('[data-testid="board-new-card-title"]')
              ?.focus();
          }, 100);
        },
      },
    ];
    const actions: PaletteRow[] = [
      ...(hasProject ? ofProject : []),
      {
        kind: "action",
        id: "new-terminal",
        label: t("commandPalette.action.newTerminal"),
        hint: formatChordLabel(chordForAction("new_terminal", bindings)),
        run: openTerminal,
      },
      {
        kind: "action",
        id: "open-usage",
        label: t("commandPalette.action.openUsage"),
        run: () => navigate({ to: "/usage" }),
      },
      {
        kind: "action",
        id: "open-attention",
        label: t("commandPalette.action.openAttention"),
        run: () => {
          document.querySelector<HTMLButtonElement>('[data-testid="needs-you-rail"]')?.click();
        },
      },
      {
        kind: "action",
        id: "open-needs-you",
        label: t("nav.needsYou"),
        run: () => navigate({ to: "/needs-you" }),
      },
      {
        kind: "action",
        id: "new-request",
        label: t("ide.request.new"),
        hint: formatChordLabel("mod+n"),
        run: () => {
          window.dispatchEvent(new KeyboardEvent("keydown", { key: "n", metaKey: true }));
        },
      },
      {
        kind: "action",
        id: "close-tab",
        label: t("commandPalette.action.closeTab"),
        hint: formatChordLabel("mod+w"),
        run: () => {
          window.dispatchEvent(new KeyboardEvent("keydown", { key: "w", metaKey: true }));
        },
      },
      {
        kind: "action",
        id: "split-editor",
        label: t("ide.layout.split"),
        hint: formatChordLabel("mod+\\"),
        run: () => {
          window.dispatchEvent(new KeyboardEvent("keydown", { key: "\\", metaKey: true }));
        },
      },
      {
        kind: "action",
        id: "toggle-terminal",
        label: t("commandPalette.action.toggleTerminal"),
        hint: formatChordLabel("ctrl+`"),
        run: () => {
          window.dispatchEvent(new KeyboardEvent("keydown", { key: "`", ctrlKey: true }));
        },
      },
      {
        kind: "action",
        id: "toggle-sidebar",
        label: t("commandPalette.action.toggleSidebar"),
        hint: formatChordLabel("mod+b"),
        run: () => {
          window.dispatchEvent(new KeyboardEvent("keydown", { key: "b", metaKey: true }));
        },
      },
      {
        kind: "action",
        id: "toggle-right-sidebar",
        label: t("commandPalette.action.toggleRightSidebar"),
        hint: formatChordLabel("mod+alt+b"),
        run: () => {
          window.dispatchEvent(
            new KeyboardEvent("keydown", { key: "b", metaKey: true, altKey: true }),
          );
        },
      },
      {
        kind: "action",
        id: "run-action",
        label: t("commandPalette.action.runAction"),
        run: () => {
          document
            .querySelector<HTMLButtonElement>('[data-testid="sidebar-more-trigger"]')
            ?.click();
          window.setTimeout(() => {
            document.querySelector<HTMLButtonElement>('[data-testid="run-action"]')?.click();
          }, 450);
        },
      },
      {
        kind: "action",
        id: "agent-profiles",
        label: t("commandPalette.action.agentProfiles"),
        run: () => navigate({ to: "/agents" }),
      },
      {
        kind: "action",
        id: "run-doctor",
        label: t("commandPalette.action.runDoctor"),
        run: () => navigate({ to: "/doctor" }),
      },
      {
        kind: "action",
        id: "export-support-bundle",
        label: t("commandPalette.action.exportSupportBundle"),
        run: () => exportBundle.mutate(),
      },
      {
        kind: "action",
        id: "agents-rescan",
        label: t("commandPalette.action.rescanAgents"),
        run: () => {
          rescan.mutate();
        },
      },
    ];
    if (activeProjectId) {
      actions.push({
        kind: "action",
        id: "agents-sync-rules",
        label: t("commandPalette.action.syncRules"),
        run: () => syncRules.mutate({ projectId: activeProjectId }),
      });
    }
    const themes: PaletteRow[] = (["light", "dark", "system"] as ThemePreference[]).map(
      (theme) => ({
        kind: "action",
        id: `theme-${theme}`,
        label: t(`commandPalette.theme.${theme}`),
        run: () => {
          setThemePreference(theme);
          const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
          const resolved = resolveTheme(theme, prefersDark);
          document.documentElement.classList.toggle("dark", resolved === "dark");
        },
      }),
    );
    return [...nav, ...actions, ...themes];
  }, [
    activeProjectId,
    bindings,
    exportBundle,
    hasProject,
    navigate,
    rescan,
    setThemePreference,
    syncRules,
    t,
    openPalette,
    openTerminal,
  ]);

  const projectRows = useMemo((): PaletteRow[] => {
    const projects = projectsQuery.data ?? [];
    return projects.map((project) => ({
      kind: "action",
      id: `project-${project.id}`,
      label: project.displayName,
      icon: iconOf(project),
      hint: project.id === activeProjectId ? t("commandPalette.projectSwitcher.active") : undefined,
      run: () => {
        setActiveProjectId(project.id);
        navigate({ to: "/board" });
      },
    }));
  }, [activeProjectId, navigate, projectsQuery.data, setActiveProjectId, t]);

  const workspaceRows = useMemo((): PaletteRow[] => {
    return searchHits.map((hit) => ({
      kind: "action",
      id: `search-${hit.projectId}-${hit.kind}-${hit.entityId}`,
      label: hit.title,
      hint: t(`commandPalette.search.kind.${hit.kind}`),
      run: () => navigateSearchHit(hit),
    }));
  }, [navigateSearchHit, searchHits, t]);

  const paletteRows = useMemo(() => {
    if (mode === "projectSwitcher") {
      return projectRows;
    }
    const q = query.trim().toLowerCase();
    const commands = q
      ? defaultActions.filter((row) => row.kind === "action" && row.label.toLowerCase().includes(q))
      : defaultActions;
    return [...workspaceRows, ...commands];
  }, [defaultActions, mode, projectRows, query, workspaceRows]);

  useEffect(() => {
    const q = query.trim();
    if (!open || mode !== "default" || q.length < SEARCH_MIN_CHARS) {
      setSearchHits([]);
      setSearching(false);
      return;
    }
    let cancelled = false;
    setSearching(true);
    const handle = window.setTimeout(() => {
      readModel
        .searchWorkspace({ query: q, projectId: activeProjectId, limit: 20 })
        .then((hits) => {
          if (!cancelled) {
            setSearchHits(hits);
          }
        })
        .finally(() => {
          if (!cancelled) {
            setSearching(false);
          }
        });
    }, SEARCH_DEBOUNCE_MS);
    return () => {
      cancelled = true;
      window.clearTimeout(handle);
    };
  }, [activeProjectId, mode, open, query, readModel]);

  useEffect(() => {
    if (!open) {
      setQuery("");
      setSearchHits([]);
    }
  }, [open]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (shouldIgnoreGlobalShortcut(event)) {
        return;
      }
      const tryToggle = (actionId: string, paletteMode: CommandPaletteMode) => {
        const chord = chordForAction(actionId, bindings);
        if (chord && keyboardEventMatchesChord(event, chord)) {
          event.preventDefault();
          togglePalette(paletteMode);
        }
      };
      tryToggle("command_palette", "default");
      tryToggle("project_switcher", "projectSwitcher");
      if (hasProject && keyboardEventMatchesChord(event, chordForAction("new_card", bindings))) {
        event.preventDefault();
        navigate({ to: "/board" });
      }
      if (keyboardEventMatchesChord(event, chordForAction("new_terminal", bindings))) {
        event.preventDefault();
        openTerminal();
      }
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [bindings, hasProject, navigate, openTerminal, togglePalette]);

  const actionRows = paletteRows.filter(
    (row): row is Extract<PaletteRow, { kind: "action" }> => row.kind === "action",
  );
  const useVirtual = actionRows.length >= VIRTUALIZE_MIN_ITEMS;

  return (
    <CommandDialog
      open={open}
      onOpenChange={setOpen}
      title={
        mode === "projectSwitcher"
          ? t("commandPalette.projectSwitcher.title")
          : t("commandPalette.title")
      }
      description={t("commandPalette.description")}
      className="sm:max-w-lg"
    >
      <div data-testid="command-palette-dialog" className="contents">
        <Command shouldFilter={mode === "projectSwitcher"}>
          <CommandInput
            value={query}
            onValueChange={setQuery}
            placeholder={
              mode === "projectSwitcher"
                ? t("commandPalette.projectSwitcher.placeholder")
                : t("commandPalette.inputPlaceholder")
            }
            data-testid="command-palette-input"
          />
          <CommandList>
            <CommandEmpty>
              {searching
                ? t("commandPalette.search.loading")
                : mode === "projectSwitcher"
                  ? t("commandPalette.projectSwitcher.empty")
                  : t("commandPalette.empty")}
            </CommandEmpty>
            {mode === "projectSwitcher" ? (
              <CommandGroup heading={t("commandPalette.projectSwitcher.section")}>
                {useVirtual ? (
                  <VirtualCommandItems items={actionRows} onSelect={(row) => runAction(row.run)} />
                ) : (
                  actionRows.map((row) => (
                    <CommandItem
                      key={row.id}
                      value={row.label}
                      onSelect={() => runAction(row.run)}
                      data-testid={`command-palette-item-${row.id}`}
                    >
                      {row.icon ? <ProjectTile icon={row.icon} size="sm" /> : null}
                      <span className="flex-1">{row.label}</span>
                      {row.hint ? (
                        <span className="text-xs text-text-muted">{row.hint}</span>
                      ) : null}
                    </CommandItem>
                  ))
                )}
              </CommandGroup>
            ) : (
              <>
                {workspaceRows.length > 0 ? (
                  <CommandGroup heading={t("commandPalette.search.section")}>
                    {workspaceRows.map((row) => (
                      <CommandItem
                        key={row.id}
                        value={row.label}
                        onSelect={() => {
                          if (row.kind === "action") {
                            runAction(row.run);
                          }
                        }}
                      >
                        <span className="flex-1">{row.label}</span>
                        {row.kind === "action" && row.hint ? (
                          <span className="text-xs text-text-muted">{row.hint}</span>
                        ) : null}
                      </CommandItem>
                    ))}
                  </CommandGroup>
                ) : null}
                <CommandSeparator />
                <CommandGroup heading={t("commandPalette.commands.section")}>
                  {useVirtual ? (
                    <VirtualCommandItems
                      items={actionRows.filter((row) => !row.id.startsWith("search-"))}
                      onSelect={(row) => runAction(row.run)}
                    />
                  ) : (
                    actionRows
                      .filter((row) => !row.id.startsWith("search-"))
                      .map((row) => (
                        <CommandItem
                          key={row.id}
                          value={row.label}
                          onSelect={() => runAction(row.run)}
                          data-testid={`command-palette-item-${row.id}`}
                        >
                          <span className="flex-1">{row.label}</span>
                          {row.hint ? (
                            <span className="text-xs text-text-muted">{row.hint}</span>
                          ) : null}
                        </CommandItem>
                      ))
                  )}
                </CommandGroup>
              </>
            )}
          </CommandList>
        </Command>
      </div>
    </CommandDialog>
  );
}

function VirtualCommandItems({
  items,
  onSelect,
}: {
  items: Extract<PaletteRow, { kind: "action" }>[];
  onSelect: (row: Extract<PaletteRow, { kind: "action" }>) => void;
}) {
  const parentRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 36,
    overscan: 8,
  });

  return (
    <div ref={parentRef} className="max-h-72 overflow-auto">
      <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
        {virtualizer.getVirtualItems().map((virtualRow) => {
          const row = items[virtualRow.index];
          if (!row) {
            return null;
          }
          return (
            <CommandItem
              key={row.id}
              value={row.label}
              onSelect={() => onSelect(row)}
              data-testid={`command-palette-item-${row.id}`}
              style={{
                position: "absolute",
                top: 0,
                left: 0,
                width: "100%",
                transform: `translateY(${virtualRow.start}px)`,
              }}
            >
              <span className="flex-1">{row.label}</span>
              {row.hint ? <span className="text-xs text-text-muted">{row.hint}</span> : null}
            </CommandItem>
          );
        })}
      </div>
    </div>
  );
}
