import { useTranslation } from "react-i18next";
import { useChooseSubjectReader } from "@/application/useCases/knowledge/useChooseSubjectReader";
import { useMemorySettings } from "@/application/useCases/knowledge/useMemorySettings";
import { useSubjectReading } from "@/application/useCases/knowledge/useSubjectReading";
import { Button } from "@/presentation/components/ui/button";
import { SubjectReaderForm } from "@/presentation/features/knowledge/SubjectReaderForm";
import { SubjectReadingNotice } from "@/presentation/features/knowledge/SubjectReadingNotice";

type SubjectReadingSectionProps = {
  projectId: string;
  /** Whether there is something to search in. */
  hasKnowledge: boolean;
};

/** Asks once how to search by subject, and then only shows how it goes. */
export function SubjectReadingSection({ projectId, hasKnowledge }: SubjectReadingSectionProps) {
  const { t } = useTranslation();
  const reading = useSubjectReading(projectId).data;
  const own = useMemorySettings(projectId).data?.own;
  const general = useMemorySettings(null).data?.own;
  const choose = useChooseSubjectReader(projectId);
  if (!reading || !own || !general) {
    return null;
  }
  if (own.subjects !== null || general.subjects !== null) {
    return <SubjectReadingNotice projectId={projectId} reading={reading} />;
  }
  if (!hasKnowledge) {
    return null;
  }
  return (
    <section
      className="space-y-3 rounded-xl border border-border-hairline bg-surface-elevated p-4"
      aria-label={t("knowledge.subjects.title")}
      data-testid="subject-reader-ask"
    >
      <header className="space-y-0.5">
        <h3 className="text-base font-semibold">{t("knowledge.subjects.title")}</h3>
        <p className="text-sm text-text-secondary">{t("knowledge.subjects.text")}</p>
      </header>
      <SubjectReaderForm projectId={projectId} reading={reading} picked="cli">
        <Button
          size="sm"
          variant="ghost"
          disabled={choose.isPending}
          onClick={() => choose.mutate({ reader: "nobody", key: null, cli: null })}
        >
          {t("knowledge.subjects.onlyWords")}
        </Button>
      </SubjectReaderForm>
    </section>
  );
}
