import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/presentation/components/ui/empty";

export function KnowledgeTabShell({
  children,
  loading,
  error,
  empty,
  onCreate,
  createLabel,
  emptyLabel,
}: {
  children: ReactNode;
  loading: boolean;
  error: boolean;
  empty?: boolean;
  onCreate: () => void;
  createLabel: string;
  emptyLabel: string;
}) {
  const { t } = useTranslation();
  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <Button variant="outline" size="sm" animatedIcon="plus" onClick={onCreate}>
          {createLabel}
        </Button>
      </div>
      {loading ? <p className="text-sm text-muted-foreground">{t("state.loading")}</p> : null}
      {error ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
      {empty ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{emptyLabel}</EmptyTitle>
            <EmptyDescription>{t("knowledge.section.subtitle")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : null}
      {children}
    </div>
  );
}
