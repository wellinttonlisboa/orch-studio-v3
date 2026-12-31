import { ChevronDown, Layers } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import type { ProjectWorkspace } from "@/domain/workspace/projectWorkspace";
import { Checkbox } from "@/presentation/components/ui/checkbox";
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

type RequestInitiativeProjectPickerProps = {
  projects: Project[];
  workspaces: ProjectWorkspace[];
  workspaceId: string | null;
  selected: string[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onChange: (workspaceId: string, projectIds: string[]) => void;
};

function tile(project: Project | undefined, size: string) {
  if (!project) {
    return null;
  }
  return <ProjectTile icon={iconOf(project)} size="sm" className={size} />;
}

/** Multi-project chip for an initiative. Selection stays inside one workspace. */
export function RequestInitiativeProjectPicker({
  projects,
  workspaces,
  workspaceId,
  selected,
  open,
  onOpenChange,
  onChange,
}: RequestInitiativeProjectPickerProps) {
  const { t } = useTranslation();
  const [search, setSearch] = useState("");
  const workspace = workspaces.find((own) => own.id === workspaceId) ?? workspaces[0] ?? null;
  const members = (workspace?.projectIds ?? [])
    .map((id) => projects.find((own) => own.id === id))
    .filter((own): own is Project => Boolean(own));
  const others = projects.filter((own) => !(workspace?.projectIds ?? []).includes(own.id));
  const needle = search.trim().toLowerCase();
  const visibleMembers = useMemo(() => {
    if (!needle) {
      return members;
    }
    return members.filter(
      (own) =>
        own.displayName.toLowerCase().includes(needle) || own.id.toLowerCase().includes(needle),
    );
  }, [members, needle]);
  const chosen = selected
    .map((id) => projects.find((own) => own.id === id))
    .filter((own): own is Project => Boolean(own));
  const toggle = (projectId: string) => {
    if (!workspace) {
      return;
    }
    const next = selected.includes(projectId)
      ? selected.filter((own) => own !== projectId)
      : [...selected, projectId];
    const ordered = workspace.projectIds.filter((own) => next.includes(own));
    onChange(workspace.id, ordered);
  };
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>
        <button
          type="button"
          className="inline-flex h-8 max-w-[14rem] items-center gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated px-2 text-xs font-medium"
          aria-label={t("missionControl.request.initiative.projects")}
          data-testid="initiative-project-chip"
        >
          <span className="flex items-center -space-x-1">
            {chosen.slice(0, 3).map((own) => (
              <span key={own.id}>{tile(own, "size-[18px] rounded-[5px] text-[8.5px]")}</span>
            ))}
          </span>
          <span className="truncate">
            {workspace
              ? t("missionControl.request.initiative.chip", {
                  workspace: workspace.name,
                  count: selected.length,
                })
              : t("missionControl.request.initiative.pick")}
          </span>
          <ChevronDown className="size-3 text-text-muted" aria-hidden />
        </button>
      </PopoverTrigger>
      <PopoverContent
        align="start"
        side="top"
        className="w-[508px] bg-popover p-0"
        data-testid="initiative-project-picker"
      >
        <Command
          shouldFilter={false}
          className="[&_[cmdk-input-wrapper]]:mx-2 [&_[cmdk-input-wrapper]]:mt-2 [&_[cmdk-input-wrapper]]:rounded-lg [&_[cmdk-input-wrapper]]:border [&_[cmdk-input-wrapper]]:border-accent-brand [&_[cmdk-input-wrapper]]:px-2"
        >
          <div className="relative">
            <CommandInput
              value={search}
              onValueChange={setSearch}
              placeholder={t("missionControl.request.initiative.search")}
              aria-label={t("missionControl.request.initiative.search")}
              className="pr-24"
            />
            <span className="pointer-events-none absolute top-1/2 right-5 -translate-y-1/2 text-[11px] text-text-muted">
              {t("missionControl.request.initiative.selected", { count: selected.length })}
            </span>
          </div>
          {workspaces.length > 1 ? (
            <div className="flex flex-wrap gap-1 border-b border-border-hairline px-3 py-2">
              {workspaces.map((own) => (
                <button
                  key={own.id}
                  type="button"
                  className={cn(
                    "rounded-md px-2 py-1 text-[11px]",
                    own.id === workspace?.id
                      ? "bg-accent-muted font-semibold"
                      : "hover:bg-surface-interactive",
                  )}
                  onClick={() => onChange(own.id, own.projectIds)}
                >
                  {own.name}
                </button>
              ))}
            </div>
          ) : null}
          {workspace ? (
            <div className="px-2 py-2">
              <div className="flex items-center gap-2 px-2 py-1.5">
                <Checkbox
                  checked={selected.length === workspace.projectIds.length && selected.length > 0}
                  onCheckedChange={() =>
                    onChange(
                      workspace.id,
                      selected.length === workspace.projectIds.length
                        ? []
                        : [...workspace.projectIds],
                    )
                  }
                  aria-label={workspace.name}
                />
                <Layers className="size-3.5 text-text-muted" aria-hidden />
                <span className="text-xs font-semibold">{workspace.name}</span>
                <span className="rounded-md bg-surface-canvas px-1.5 py-0.5 text-[10px] text-text-muted">
                  {t("missionControl.request.initiative.workspace")}
                </span>
                <button
                  type="button"
                  className="ml-auto text-[11px] text-accent-brand-bright"
                  onClick={() => onChange(workspace.id, [...workspace.projectIds])}
                >
                  {t("missionControl.request.initiative.selectAll")}
                </button>
              </div>
              <CommandList>
                {visibleMembers.length === 0 ? (
                  <CommandEmpty>{t("missionControl.request.noProject")}</CommandEmpty>
                ) : null}
                {visibleMembers.map((own, index) => {
                  const wave = workspace.projectIds.indexOf(own.id) + 1;
                  const producer = workspace.projectIds[0] === own.id;
                  return (
                    <CommandItem
                      key={own.id}
                      value={own.id}
                      className={cn(
                        "flex w-full items-center gap-2 rounded-lg px-2 py-2 text-left",
                        selected.includes(own.id)
                          ? "bg-accent-muted"
                          : "hover:bg-surface-interactive",
                      )}
                      onSelect={() => toggle(own.id)}
                    >
                      <Checkbox checked={selected.includes(own.id)} aria-label={own.displayName} />
                      {tile(own, "size-[18px] rounded-[5px] text-[8.5px]")}
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-xs font-semibold">
                          {own.displayName}
                        </span>
                        <span className="block truncate text-[11px] text-text-muted">
                          {producer
                            ? t("missionControl.request.initiative.producer")
                            : t("missionControl.request.initiative.consumer")}
                        </span>
                      </span>
                      <span className="text-[11px] text-text-muted">
                        {t("missionControl.request.initiative.wave", { wave: wave || index + 1 })}
                      </span>
                    </CommandItem>
                  );
                })}
              </CommandList>
            </div>
          ) : (
            <p className="px-3 py-4 text-xs text-text-muted">
              {t("missionControl.request.initiative.noWorkspace")}
            </p>
          )}
          {others.length > 0 ? (
            <div className="border-t border-border-hairline px-3 py-2">
              <p className="mb-1 text-[11px] text-text-muted">
                {t("missionControl.request.initiative.other")}
              </p>
              <div className="flex flex-wrap items-center gap-2">
                {others.map((own) => (
                  <span
                    key={own.id}
                    className="inline-flex items-center gap-1 rounded-md border border-border-hairline px-1.5 py-0.5 text-[11px] text-text-muted"
                  >
                    {tile(own, "size-[16px] rounded-[4px] text-[8px]")}
                    {own.displayName}
                  </span>
                ))}
                {workspace ? (
                  <span className="ml-auto text-[11px] text-text-muted">
                    {t("missionControl.request.initiative.outside", { workspace: workspace.name })}
                  </span>
                ) : null}
              </div>
            </div>
          ) : null}
          <div className="flex items-center justify-between border-t border-border-hairline px-3 py-2">
            <p className="text-[11px] text-text-muted">
              {t("missionControl.request.initiative.choose")}
            </p>
            <button
              type="button"
              className="text-xs font-medium text-accent-brand-bright"
              onClick={() => onOpenChange(false)}
            >
              {t("missionControl.request.initiative.done")}
            </button>
          </div>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
