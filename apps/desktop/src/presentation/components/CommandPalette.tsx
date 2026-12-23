import { useNavigate } from "@tanstack/react-router";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useRescanAgents } from "@/application/useCases/useDetectedAgents";
import { useSyncAgentRules } from "@/application/useCases/useSyncAgentRules";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { cn } from "@/presentation/lib/cn";
import { resolveTheme, type ThemePreference, useUiStore } from "@/stores/uiStore";

type PaletteItem = {
  id: string;
  label: string;
  hint?: string;
  run: () => void;
};

export function CommandPalette() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const activeProjectId = useUiStore((s) => s.activeProjectId);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const rescan = useRescanAgents();
  const syncRules = useSyncAgentRules();

  const items = useMemo((): PaletteItem[] => {
    const nav: PaletteItem[] = [
      { id: "nav-home", label: t("nav.home"), run: () => navigate({ to: "/" }) },
      { id: "nav-board", label: t("nav.board"), run: () => navigate({ to: "/board" }) },
      { id: "nav-sprints", label: t("nav.sprints"), run: () => navigate({ to: "/sprints" }) },
      {
        id: "nav-knowledge",
        label: t("nav.knowledge"),
        run: () => navigate({ to: "/knowledge" }),
      },
      { id: "nav-mcp", label: t("nav.mcp"), run: () => navigate({ to: "/mcp" }) },
      { id: "nav-doctor", label: t("nav.doctor"), run: () => navigate({ to: "/doctor" }) },
      { id: "nav-agents", label: t("nav.agents"), run: () => navigate({ to: "/agents" }) },
    ];
    const actions: PaletteItem[] = [
      {
        id: "agents-rescan",
        label: t("commandPalette.action.rescanAgents"),
        hint: t("commandPalette.shortcut.hint"),
        run: () => {
          rescan.mutate();
        },
      },
    ];
    if (activeProjectId) {
      actions.push({
        id: "agents-sync-rules",
        label: t("commandPalette.action.syncRules"),
        run: () => {
          syncRules.mutate({ projectId: activeProjectId });
        },
      });
    }
    const themes: PaletteItem[] = (["light", "dark", "system"] as ThemePreference[]).map(
      (mode) => ({
        id: `theme-${mode}`,
        label: t(`commandPalette.theme.${mode}`),
        run: () => {
          setThemePreference(mode);
          const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
          const resolved = resolveTheme(mode, prefersDark);
          document.documentElement.classList.toggle("dark", resolved === "dark");
        },
      }),
    );
    return [...nav, ...actions, ...themes];
  }, [activeProjectId, navigate, rescan, setThemePreference, syncRules, t]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      return items;
    }
    return items.filter((item) => item.label.toLowerCase().includes(q));
  }, [items, query]);

  const runItem = useCallback(
    (index: number) => {
      const item = filtered[index];
      if (!item) {
        return;
      }
      item.run();
      setOpen(false);
      setQuery("");
      setSelected(0);
    },
    [filtered],
  );

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
      if (mod && event.key.toLowerCase() === "k") {
        const target = event.target;
        if (!event.metaKey && target instanceof Element && target.closest(".xterm") !== null) {
          return;
        }
        event.preventDefault();
        setOpen((value) => !value);
        return;
      }
      if (!open) {
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        setOpen(false);
        return;
      }
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setSelected((i) => Math.min(i + 1, Math.max(filtered.length - 1, 0)));
      }
      if (event.key === "ArrowUp") {
        event.preventDefault();
        setSelected((i) => Math.max(i - 1, 0));
      }
      if (event.key === "Enter") {
        event.preventDefault();
        runItem(selected);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [filtered.length, open, runItem, selected]);

  const shortcutLabel =
    typeof navigator !== "undefined" && /Mac/i.test(navigator.platform) ? "⌘K" : "Ctrl+K";

  return (
    <>
      <button
        type="button"
        className="hidden items-center gap-2 rounded-md border border-border-hairline bg-surface-1 px-2 py-1 text-xs text-text-secondary hover:text-text-primary sm:flex"
        aria-label={t("commandPalette.trigger", { shortcut: shortcutLabel })}
        onClick={() => setOpen(true)}
      >
        <span>{t("commandPalette.placeholder")}</span>
        <kbd className="rounded border border-border-hairline bg-surface-2 px-1.5 py-0.5 font-mono text-[10px]">
          {shortcutLabel}
        </kbd>
      </button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="gap-3 p-0 sm:max-w-lg" showCloseButton={false}>
          <DialogHeader className="sr-only">
            <DialogTitle>{t("commandPalette.title")}</DialogTitle>
            <DialogDescription>{t("commandPalette.description")}</DialogDescription>
          </DialogHeader>
          <div className="border-b border-border-hairline p-3">
            <Input
              autoFocus
              value={query}
              onChange={(event) => {
                setQuery(event.target.value);
                setSelected(0);
              }}
              placeholder={t("commandPalette.inputPlaceholder")}
              aria-label={t("commandPalette.inputPlaceholder")}
              className="border-0 shadow-none focus-visible:ring-0"
            />
          </div>
          <div className="max-h-72 overflow-auto p-2">
            {filtered.map((item, index) => (
              <button
                key={item.id}
                type="button"
                aria-current={index === selected ? "true" : undefined}
                className={cn(
                  "flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-sm",
                  index === selected ? "bg-accent-muted text-text-primary" : "text-text-secondary",
                )}
                onMouseEnter={() => setSelected(index)}
                onClick={() => {
                  runItem(index);
                }}
              >
                <span>{item.label}</span>
                {item.hint ? (
                  <kbd className="text-[10px] text-text-secondary">{item.hint}</kbd>
                ) : null}
              </button>
            ))}
            {filtered.length === 0 ? (
              <p className="px-3 py-6 text-center text-sm text-text-secondary">
                {t("commandPalette.empty")}
              </p>
            ) : null}
          </div>
        </DialogContent>
      </Dialog>
    </>
  );
}
