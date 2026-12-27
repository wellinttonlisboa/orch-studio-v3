import { useTranslation } from "react-i18next";
import { type IssueSearch, isNarrowed } from "@/domain/issue/issueSearch";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyContent, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";

type NoIssuesProps = { search: IssueSearch; onClear: () => void };

export function NoIssues({ search, onClear }: NoIssuesProps) {
  const { t } = useTranslation();
  const narrowed = isNarrowed(search);
  return (
    <Empty className="border border-border-hairline bg-surface-elevated" role="status">
      <EmptyHeader>
        <EmptyTitle>{t(narrowed ? "issues.noneFound" : "issues.noneOpen")}</EmptyTitle>
      </EmptyHeader>
      {narrowed ? (
        <EmptyContent>
          <Button type="button" size="sm" variant="outline" onClick={onClear}>
            {t("issues.clearFilters")}
          </Button>
        </EmptyContent>
      ) : null}
    </Empty>
  );
}
