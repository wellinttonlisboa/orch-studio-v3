import { ListFilter } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import {
  fitsPick,
  GIT_PICKS,
  OPENED_PICKS,
  type ProjectPick,
  type ProjectPickCount,
  samePick,
  valuesOf,
} from "@/domain/project/projectFilter";
import type { ProjectRow } from "@/domain/project/projectRow";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { usePickLabel } from "@/presentation/features/projects/toolbar/usePickLabel";

type ProjectFilterMenuProps = {
  rows: ProjectRow[];
  picks: ProjectPick[];
  /** How many projects the filters leave. */
  found: number;
  onChange: (picks: ProjectPick[]) => void;
};

/** Every value to filter by, with how many projects have it. */
export function ProjectFilterMenu({ rows, picks, found, onChange }: ProjectFilterMenuProps) {
  const { t } = useTranslation();
  const now = Date.now();
  const counted = (facet: "git" | "opened", values: readonly string[]): ProjectPickCount[] =>
    values.map((value) => ({
      facet,
      value,
      count: rows.filter((row) => fitsPick(row, { facet, value }, now)).length,
    }));
  const columns = [
    { facet: "git", values: counted("git", GIT_PICKS) },
    { facet: "stack", values: valuesOf(rows, "stack") },
    { facet: "opened", values: counted("opened", OPENED_PICKS) },
  ] as const;
  const toggle = ({ facet, value }: ProjectPick) => {
    const others = picks.filter((own) => !samePick(own, { facet, value }));
    onChange(others.length < picks.length ? others : [...picks, { facet, value }]);
  };
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="secondary"
          className="h-7 text-xs"
          data-testid="projects-filters"
        >
          <ListFilter className="size-3.5" aria-hidden />
          {t("projects.filter.title")}
          {picks.length > 0 ? (
            <span className="grid h-4 min-w-4 place-items-center rounded-full bg-accent-brand px-1 text-[11px] text-accent-brand-foreground tabular-nums">
              {picks.length}
            </span>
          ) : null}
        </Button>
      </PopoverTrigger>
      <PopoverContent align="end" sideOffset={14} className="w-[min(620px,90vw)] p-0">
        <div className="grid gap-3 p-3 sm:grid-cols-3">
          {columns.map(({ facet, values }) =>
            values.length > 0 ? (
              <fieldset key={facet} className="min-w-0">
                <legend className="px-2 pb-1.5 text-xs font-semibold text-text-muted">
                  {t(`projects.filter.facet.${facet}`)}
                </legend>
                <div className="max-h-64 overflow-y-auto">
                  {values.map((own) => (
                    <PickRow
                      key={own.value}
                      pick={own}
                      checked={picks.some((pick) => samePick(pick, own))}
                      onToggle={() => toggle(own)}
                    />
                  ))}
                </div>
              </fieldset>
            ) : null,
          )}
        </div>
        <footer className="flex items-center gap-3 border-t border-border-hairline py-2 pr-2 pl-5 text-xs text-text-secondary">
          <span className="flex-1">
            {t("projects.filter.found", { found, count: rows.length })}
          </span>
          <Button
            size="sm"
            variant="ghost"
            className="text-xs"
            disabled={picks.length === 0}
            onClick={() => onChange([])}
          >
            {t("projects.filter.clear")}
          </Button>
        </footer>
      </PopoverContent>
    </Popover>
  );
}

type PickRowProps = { pick: ProjectPickCount; checked: boolean; onToggle: () => void };

function PickRow({ pick, checked, onToggle }: PickRowProps) {
  const id = useId();
  const labelOf = usePickLabel();
  return (
    <label
      htmlFor={id}
      className="flex h-8 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px] hover:bg-surface-interactive/60 has-[[data-state=checked]]:bg-surface-interactive"
    >
      <Checkbox id={id} checked={checked} onCheckedChange={onToggle} />
      <span className="min-w-0 flex-1 truncate">{labelOf(pick)}</span>
      <span className="text-xs text-text-muted tabular-nums">{pick.count}</span>
    </label>
  );
}
