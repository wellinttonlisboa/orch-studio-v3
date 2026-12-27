import { useTranslation } from "react-i18next";
import type { MergeRequestSearch } from "@/domain/mergeRequest/mergeRequestSearch";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyContent, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";

type NoMergeRequestsProps = { search: MergeRequestSearch; onClear: () => void };

export function NoMergeRequests({ search, onClear }: NoMergeRequestsProps) {
  const { t } = useTranslation();
  const narrowed = search.text.trim() !== "";
  return (
    <Empty className="border border-border-hairline bg-surface-elevated" role="status">
      <EmptyHeader>
        <EmptyTitle>
          {t(narrowed ? "mergeRequests.none.found" : `mergeRequests.none.${search.view}`)}
        </EmptyTitle>
      </EmptyHeader>
      {narrowed ? (
        <EmptyContent>
          <Button type="button" size="sm" variant="outline" onClick={onClear}>
            {t("mergeRequests.clearSearch")}
          </Button>
        </EmptyContent>
      ) : null}
    </Empty>
  );
}
