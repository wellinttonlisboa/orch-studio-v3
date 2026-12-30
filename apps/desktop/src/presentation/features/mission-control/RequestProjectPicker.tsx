import { useVirtualizer } from "@tanstack/react-virtual";
import { Check, ChevronDown } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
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
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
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

/** Searchable project chip for a new request. Never a native select. */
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
  const active = projects.find((own) => own.id === activeId);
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
    estimateSize: () => 44,
    overscan: 8,
  });
  useEffect(() => {
    if (open) {
      virtualizer.measure();
    }
  }, [open, virtualizer]);
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>
        <button
          type="button"
          className="inline-flex h-8 max-w-[11rem] items-center gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated px-2 text-xs font-medium"
          aria-label={t("missionControl.request.project")}
        >
          {chosen ? (
            <ProjectTile
              icon={iconOf(chosen)}
              size="sm"
              className="size-[18px] rounded-[5px] text-[8.5px]"
            />
          ) : null}
          <span className="truncate">
            {chosen?.displayName ?? t("missionControl.request.pickProject")}
          </span>
          <ChevronDown className="size-3 shrink-0 text-text-muted" aria-hidden />
        </button>
      </PopoverTrigger>
      <PopoverContent
        align="start"
        side="top"
        className="w-[22rem] overflow-hidden rounded-xl border-border-subtle p-0 shadow-[0_14px_32px_-8px_rgba(15,23,42,0.22)]"
      >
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
          <p className="px-3 pt-2 text-[11px] font-medium text-text-muted">
            {t("missionControl.request.projects")}
          </p>
          <CommandList ref={listRef} className="max-h-56">
            {filtered.length === 0 ? (
              <CommandEmpty>{t("missionControl.request.noProject")}</CommandEmpty>
            ) : null}
            <div className="p-1">
              <div className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
                {virtualizer.getVirtualItems().map((row) => {
                  const project = filtered[row.index];
                  if (!project) {
                    return null;
                  }
                  const selected = project.id === value;
                  const status = statusOf(project.id);
                  const branch = branchOf(project.id);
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
                      <span className="min-w-0 flex-1">
                        <span className="flex items-center gap-1.5">
                          <span className={cn("truncate", selected && "font-semibold")}>
                            {project.displayName}
                          </span>
                          {project.id === activeId ? (
                            <span className="rounded bg-surface-docked px-1.5 py-0.5 text-[10px] text-text-muted">
                              {t("missionControl.active")}
                            </span>
                          ) : null}
                        </span>
                        {branch ? (
                          <span className="block truncate text-[11px] text-text-muted">
                            {branch}
                          </span>
                        ) : null}
                      </span>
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
          <div className="flex items-center justify-between border-t border-border-hairline px-3 py-2 text-[11px] text-text-muted">
            <span>
              {t("missionControl.request.keepActive", {
                project: active?.displayName ?? "",
              })}
            </span>
            <span>{t("missionControl.request.pickerKeys")}</span>
          </div>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
