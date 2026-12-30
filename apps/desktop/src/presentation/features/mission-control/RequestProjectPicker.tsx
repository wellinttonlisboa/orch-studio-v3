import { useVirtualizer } from "@tanstack/react-virtual";
import { Check, ChevronDown } from "lucide-react";
import { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { cn } from "@/presentation/lib/cn";

type RequestProjectPickerProps = {
  projects: Project[];
  value: string | null;
  branchOf: (projectId: string) => string | null;
  statusOf: (projectId: string) => { text: string; tone: "blue" | "amber" } | null;
  activeId: string | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onPick: (projectId: string) => void;
};

/** Searchable project list for a new request. Never a native select. */
export function RequestProjectPicker({
  projects,
  value,
  branchOf,
  statusOf,
  activeId,
  open,
  onOpenChange,
  onPick,
}: RequestProjectPickerProps) {
  const { t } = useTranslation();
  const [search, setSearch] = useState("");
  const listRef = useRef<HTMLDivElement | null>(null);
  const chosen = projects.find((own) => own.id === value);
  const filtered = useMemo(() => {
    const needle = search.trim().toLowerCase();
    if (!needle) {
      return projects;
    }
    return projects.filter((own) => own.displayName.toLowerCase().includes(needle));
  }, [projects, search]);
  const virtualizer = useVirtualizer({
    count: filtered.length,
    getScrollElement: () => listRef.current,
    estimateSize: () => 36,
    overscan: 8,
  });
  return (
    <div className="relative">
      <button
        type="button"
        className="flex h-9 w-full items-center justify-between rounded-lg border-2 border-accent-brand bg-surface-elevated px-2.5 text-[13px] font-medium"
        aria-label={t("missionControl.request.project")}
        aria-expanded={open}
        onClick={() => onOpenChange(!open)}
      >
        <span className="flex min-w-0 items-center gap-2">
          {chosen ? <ProjectTile icon={iconOf(chosen)} size="sm" /> : null}
          <span className="truncate">
            {chosen?.displayName ?? t("missionControl.request.pickProject")}
          </span>
          {chosen && branchOf(chosen.id) ? (
            <span className="text-xs font-normal text-text-muted">· {branchOf(chosen.id)}</span>
          ) : null}
        </span>
        <ChevronDown className="size-3.5 shrink-0 text-text-muted" aria-hidden />
      </button>
      {open ? (
        <div className="absolute z-10 mt-1.5 w-full overflow-hidden rounded-xl border border-border-subtle bg-surface-elevated shadow-[0_14px_32px_-8px_rgba(15,23,42,0.22)]">
          <Command shouldFilter={false}>
            <div className="relative">
              <CommandInput
                value={search}
                onValueChange={setSearch}
                placeholder={t("missionControl.request.searchProjects")}
                aria-label={t("missionControl.request.searchProjects")}
              />
              <span className="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2 text-[10.5px] text-text-muted">
                {t("missionControl.request.projectCount", { count: projects.length })}
              </span>
            </div>
            <CommandList>
              <CommandEmpty>{t("missionControl.request.noProject")}</CommandEmpty>
              <div ref={listRef} className="max-h-56 overflow-auto p-1">
                <div className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
                  {virtualizer.getVirtualItems().map((row) => {
                    const project = filtered[row.index];
                    if (!project) {
                      return null;
                    }
                    const selected = project.id === value;
                    const status = statusOf(project.id);
                    return (
                      <CommandItem
                        key={project.id}
                        value={project.id}
                        className={cn(
                          "absolute top-0 left-0 flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-xs",
                          selected && "bg-accent-muted font-medium text-text-primary",
                        )}
                        style={{ transform: `translateY(${row.start}px)` }}
                        onSelect={() => {
                          onPick(project.id);
                          onOpenChange(false);
                        }}
                      >
                        <ProjectTile
                          icon={iconOf(project)}
                          size="sm"
                          className="size-[18px] rounded-[5px] text-[8.5px]"
                        />
                        <span className={cn("flex-1 truncate", selected && "font-semibold")}>
                          {project.displayName}
                        </span>
                        {project.id === activeId ? (
                          <span className="rounded bg-surface-docked px-1.5 py-0.5 text-[10px] text-text-muted">
                            {t("missionControl.active")}
                          </span>
                        ) : null}
                        {status ? (
                          <span
                            className={cn(
                              "text-[11px]",
                              status.tone === "amber" ? "text-status-amber" : "text-status-blue",
                            )}
                          >
                            {status.text}
                          </span>
                        ) : null}
                        {selected ? (
                          <Check className="size-3.5 text-accent-brand-bright" aria-hidden />
                        ) : null}
                      </CommandItem>
                    );
                  })}
                </div>
              </div>
            </CommandList>
          </Command>
        </div>
      ) : null}
    </div>
  );
}
