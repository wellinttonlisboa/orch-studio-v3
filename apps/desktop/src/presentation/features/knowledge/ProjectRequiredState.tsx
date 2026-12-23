import { useTranslation } from "react-i18next";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";

export function ProjectRequiredState({ messageKey }: { messageKey: string }) {
  const { t } = useTranslation();
  return (
    <Empty className="border border-dashed">
      <EmptyHeader>
        <EmptyTitle>{t(messageKey)}</EmptyTitle>
      </EmptyHeader>
    </Empty>
  );
}
