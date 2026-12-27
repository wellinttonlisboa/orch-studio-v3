import { useTranslation } from "react-i18next";
import { useIssueFilters } from "@/application/useCases/issue/useIssueFilters";
import type { IssueOption } from "@/domain/issue/issueFilters";
import type { IssueSearch } from "@/domain/issue/issueSearch";
import { SlashSearch } from "@/presentation/components/common/SlashSearch";
import { IssueFilterMenu } from "@/presentation/features/issues/IssueFilterMenu";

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

  const anyone = { value: "", label: t("issues.filter.anyone") };
  const all = { value: "", label: t("issues.filter.all") };
  return (
    <div className="flex flex-wrap items-center gap-2">
      <SlashSearch
        value={search.text}
        label={t("issues.filter.text")}
        onChange={(text) => onChange({ text })}
        data-testid="issues-search"
      />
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
