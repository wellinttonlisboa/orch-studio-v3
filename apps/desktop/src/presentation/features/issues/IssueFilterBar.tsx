import { Search } from "lucide-react";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useIssueFilters } from "@/application/useCases/issue/useIssueFilters";
import type { IssueOption } from "@/domain/issue/issueFilters";
import type { IssueSearch } from "@/domain/issue/issueSearch";
import { Input } from "@/presentation/components/ui/input";
import { Kbd } from "@/presentation/components/ui/kbd";
import { IssueFilterMenu } from "@/presentation/features/issues/IssueFilterMenu";
import { shouldIgnoreSlashQuickSearch } from "@/presentation/lib/keyboardChord";

type IssueFilterBarProps = {
  projectId: string;
  search: IssueSearch;
  /** How many issues were found. Null while nobody knows. */
  total: number | null;
  onChange: (own: Partial<IssueSearch>) => void;
};

const named = (own: IssueOption[] | undefined) =>
  (own ?? []).map(({ id, name }) => ({ value: String(id), label: name }));

/** Narrows the list by title or number, and by what the tracker has. */
export function IssueFilterBar({ projectId, search, total, onChange }: IssueFilterBarProps) {
  const { t } = useTranslation();
  const filters = useIssueFilters(projectId, true).data;
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "/" && !shouldIgnoreSlashQuickSearch(event)) {
        event.preventDefault();
        input.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const anyone = { value: "", label: t("issues.filter.anyone") };
  const all = { value: "", label: t("issues.filter.all") };
  return (
    <div className="flex flex-wrap items-center gap-2">
      <div className="relative w-[270px]">
        <Search
          className="absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-text-muted"
          aria-hidden
        />
        <Input
          ref={input}
          className="h-8 pr-8 pl-8"
          value={search.text}
          placeholder={t("issues.filter.text")}
          aria-label={t("issues.filter.text")}
          onChange={(event) => onChange({ text: event.target.value })}
          onKeyDown={(event) => event.key === "Escape" && onChange({ text: "" })}
          data-testid="issues-search"
        />
        <Kbd className="absolute top-1/2 right-2.5 -translate-y-1/2" aria-hidden>
          /
        </Kbd>
      </div>
      <IssueFilterMenu
        label={t("issues.filter.state")}
        value={search.state}
        standard="open"
        options={[
          ...["open", "closed", "any"].map((value) => ({
            value,
            label: t(`issues.filter.state.${value}`),
          })),
          ...named(filters?.states),
        ]}
        onChange={(state) => onChange({ state })}
      />
      <IssueFilterMenu
        label={t("issues.filter.person")}
        value={search.person}
        standard=""
        options={[
          anyone,
          { value: "me", label: t("issues.filter.me") },
          { value: "nobody", label: t("issues.filter.nobody") },
          ...named(filters?.people),
        ]}
        onChange={(person) => onChange({ person })}
      />
      <IssueFilterMenu
        label={t("issues.filter.kind")}
        value={search.kind}
        standard=""
        options={[all, ...named(filters?.kinds)]}
        onChange={(kind) => onChange({ kind })}
      />
      <IssueFilterMenu
        label={t("issues.filter.version")}
        value={search.version}
        standard=""
        options={[
          { value: "", label: t("issues.filter.allVersions") },
          ...named(filters?.versions),
        ]}
        onChange={(version) => onChange({ version })}
      />
      {total === null ? null : (
        <span className="ml-auto text-[13px] text-text-muted" role="status">
          {t("issues.count", { count: total })}
        </span>
      )}
    </div>
  );
}
