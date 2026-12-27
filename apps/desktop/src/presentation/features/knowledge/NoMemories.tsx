import { Brain } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/presentation/components/ui/empty";

type NoMemoriesProps = { onDocuments: () => void; onWrite: () => void };

/** A project that nobody wrote anything about yet. */
export function NoMemories({ onDocuments, onWrite }: NoMemoriesProps) {
  const { t } = useTranslation();
  return (
    <Empty className="border" data-testid="knowledge-empty">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Brain aria-hidden />
        </EmptyMedia>
        <EmptyTitle>{t("knowledge.memory.none")}</EmptyTitle>
        <EmptyDescription>{t("knowledge.memory.noneText")}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent className="flex-row justify-center">
        <Button size="sm" onClick={onWrite}>
          {t("knowledge.memory.writeOne")}
        </Button>
        <Button size="sm" variant="outline" onClick={onDocuments}>
          {t("knowledge.memory.pickDocuments")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}
