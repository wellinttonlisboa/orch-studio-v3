import { Command as CommandPrimitive } from "cmdk";
import { Code, GitBranch, Search, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  NO_FILTER,
  type ProjectFilter,
  type ProjectPick,
  samePick,
  suggestFor,
} from "@/domain/project/projectFilter";
import { iconOf } from "@/domain/project/projectIcon";
import type { ProjectRow } from "@/domain/project/projectRow";
import { CommandGroup, CommandItem, CommandList } from "@/presentation/components/ui/command";
import { Kbd } from "@/presentation/components/ui/kbd";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { FoundWords } from "@/presentation/features/projects/toolbar/FoundWords";
import { ProjectFilterMenu } from "@/presentation/features/projects/toolbar/ProjectFilterMenu";
import { usePickLabel } from "@/presentation/features/projects/toolbar/usePickLabel";
import { formatChordLabel, keyboardEventMatchesChord } from "@/presentation/lib/keyboardChord";

const FIND = "mod+f";

type ProjectSearchProps = {
  rows: ProjectRow[];
  filter: ProjectFilter;
  found: number;
  onChange: (filter: ProjectFilter) => void;
  onOpen: (projectId: string) => void;
};

/** One field to find a project by its words and by what was picked. */
export function ProjectSearch({ rows, filter, found, onChange, onOpen }: ProjectSearchProps) {
  const { t } = useTranslation();
  const labelOf = usePickLabel();
  const input = useRef<HTMLInputElement>(null);
  const [writing, setWriting] = useState(false);
  const { words, picks } = filter;
  const suggested = suggestFor(rows, filter);
  const suggests = writing && suggested.projects.length + suggested.picks.length > 0;
  const setPicks = (next: ProjectPick[]) => onChange({ ...filter, picks: next });

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (keyboardEventMatchesChord(event, FIND)) {
        event.preventDefault();
        input.current?.focus();
        input.current?.select();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <CommandPrimitive
      shouldFilter={false}
      label={t("projects.hub.searchPlaceholder")}
      className="relative min-w-0 flex-1"
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          setWriting(false);
        } else if (event.key === "Enter" && !suggests) {
          event.preventDefault();
        } else if (event.key === "Backspace" && words === "" && picks.length > 0) {
          setPicks(picks.slice(0, -1));
        }
      }}
    >
      <div className="flex min-h-9 flex-wrap items-center gap-2 rounded-[10px] border border-border-subtle bg-surface-docked py-1 pr-1 pl-3 transition-[border-color,box-shadow] has-[input:focus-visible]:border-ring has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/30">
        <Search className="size-4 shrink-0 text-text-secondary" aria-hidden />
        {picks.map((pick) => (
          <span
            key={`${pick.facet}-${pick.value}`}
            className="flex h-[26px] items-center gap-1.5 rounded-md bg-accent-muted pr-1 pl-2 text-xs"
            data-testid="projects-pick"
          >
            <span className="text-text-secondary">{t(`projects.filter.facet.${pick.facet}`)}</span>
            <b className="font-semibold">{labelOf(pick)}</b>
            <button
              type="button"
              className="grid size-[18px] place-items-center rounded text-text-secondary hover:text-text-primary"
              aria-label={t("projects.filter.remove", { name: labelOf(pick) })}
              onClick={() => setPicks(picks.filter((own) => !samePick(own, pick)))}
            >
              <X className="size-3" aria-hidden />
            </button>
          </span>
        ))}
        <CommandPrimitive.Input
          ref={input}
          value={words}
          className="h-[26px] min-w-32 flex-1 bg-transparent text-sm outline-none placeholder:text-text-muted"
          placeholder={picks.length > 0 ? undefined : t("projects.hub.searchPlaceholder")}
          aria-label={t("projects.hub.searchPlaceholder")}
          data-testid="projects-catalog-search"
          onValueChange={(next) => {
            setWriting(true);
            onChange({ ...filter, words: next });
          }}
          onBlur={() => setWriting(false)}
        />
        {words || picks.length > 0 ? (
          <button
            type="button"
            className="px-1 text-xs text-text-secondary hover:text-text-primary"
            onClick={() => {
              onChange({ ...NO_FILTER, situation: filter.situation });
              input.current?.focus();
            }}
          >
            {t("projects.filter.clearAll")}
          </button>
        ) : (
          <Kbd className="rounded-[5px] border border-border-subtle px-1.5">
            {formatChordLabel(FIND)}
          </Kbd>
        )}
        <ProjectFilterMenu rows={rows} picks={picks} found={found} onChange={setPicks} />
      </div>
      {suggests ? (
        <CommandList
          className="absolute inset-x-0 top-full z-40 mt-2 rounded-xl border border-border-subtle bg-popover p-1 shadow-md"
          data-testid="projects-suggestions"
          // The field keeps the focus while the person picks.
          onMouseDown={(event) => event.preventDefault()}
        >
          {suggested.projects.length > 0 ? (
            <CommandGroup heading={t("projects.hub.title")}>
              {suggested.projects.map(({ project, entry }) => (
                <CommandItem
                  key={project.id}
                  value={`project-${project.id}`}
                  onSelect={() => onOpen(project.id)}
                >
                  <ProjectTile icon={iconOf(project)} size="sm" />
                  <span className="min-w-0 flex-1 truncate font-medium">
                    <FoundWords text={project.displayName} words={words} />
                  </span>
                  <span className="truncate text-xs text-text-muted">{entry.shortPath}</span>
                </CommandItem>
              ))}
            </CommandGroup>
          ) : null}
          {suggested.picks.length > 0 ? (
            <CommandGroup heading={t("projects.filter.by")}>
              {suggested.picks.map((pick) => {
                const Icon = pick.facet === "branch" ? GitBranch : Code;
                return (
                  <CommandItem
                    key={`${pick.facet}-${pick.value}`}
                    value={`${pick.facet}-${pick.value}`}
                    onSelect={() =>
                      onChange({
                        ...filter,
                        words: "",
                        picks: [...picks, { facet: pick.facet, value: pick.value }],
                      })
                    }
                  >
                    <Icon className="text-text-muted" aria-hidden />
                    <span className="text-text-secondary">
                      {t(`projects.filter.facet.${pick.facet}`)}
                    </span>
                    <span className="min-w-0 flex-1 truncate font-medium">
                      <FoundWords text={pick.value} words={words} />
                    </span>
                    <span className="text-xs text-text-muted">
                      {t("projects.filter.count", { count: pick.count })}
                    </span>
                  </CommandItem>
                );
              })}
            </CommandGroup>
          ) : null}
        </CommandList>
      ) : null}
    </CommandPrimitive>
  );
}
