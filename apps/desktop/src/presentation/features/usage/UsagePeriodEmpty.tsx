import { useTranslation } from "react-i18next";
import { Empty, EmptyDescription, EmptyTitle } from "@/presentation/components/ui/empty";

/** Shown when a period has no consumption. */
export function UsagePeriodEmpty({ testId }: { testId: string }) {
  const { t } = useTranslation();
  return (
    <Empty className="gap-2 py-8" data-testid={testId}>
      <EmptyTitle className="text-base font-semibold">{t("usage.empty.title")}</EmptyTitle>
      <EmptyDescription>{t("usage.empty.text")}</EmptyDescription>
    </Empty>
  );
}
