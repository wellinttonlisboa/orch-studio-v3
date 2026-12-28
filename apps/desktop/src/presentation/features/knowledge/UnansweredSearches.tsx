import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveMemory } from "@/application/useCases/knowledge/useSaveMemory";
import {
  useForgetUnanswered,
  useUnansweredSearches,
} from "@/application/useCases/knowledge/useUnansweredSearches";
import { NEW_MEMORY } from "@/domain/knowledge/memory";
import { Button } from "@/presentation/components/ui/button";
import { MemoryDialog } from "@/presentation/features/knowledge/MemoryDialog";
import { PlaceLink } from "@/presentation/features/knowledge/PlaceLink";

const FIRST = 4;

/** What agents looked for and did not find: it tells a person what is worth to write. */
export function UnansweredSearches({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const searches = useUnansweredSearches(projectId).data ?? [];
  const forget = useForgetUnanswered(projectId);
  const save = useSaveMemory(projectId);
  const [all, setAll] = useState(false);
  const [answering, setAnswering] = useState<string | null>(null);
  if (searches.length === 0) {
    return null;
  }
  return (
    <section
      className="space-y-2"
      aria-label={t("knowledge.unanswered.title")}
      data-testid="knowledge-unanswered"
    >
      <header className="flex min-h-8 flex-wrap items-center gap-x-2.5">
        <h3 className="text-sm font-semibold">{t("knowledge.unanswered.title")}</h3>
        <span className="text-[13px] text-text-secondary">{t("knowledge.unanswered.text")}</span>
      </header>
      <ul className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
        {searches.slice(0, all ? undefined : FIRST).map((own) => (
          <li key={own.text} className="flex flex-wrap items-center gap-x-3 gap-y-2 px-3.5 py-2.5">
            <div className="min-w-52 flex-1 space-y-0.5">
              <p className="text-sm break-words">{own.text}</p>
              <div className="flex flex-wrap items-center gap-x-3 text-text-secondary">
                <PlaceLink place={own.origin} at={own.lastAtUnixMs} />
                {own.times > 1 ? (
                  <span className="text-[13px]">
                    {t("knowledge.unanswered.times", { count: own.times })}
                  </span>
                ) : null}
              </div>
            </div>
            <div className="ml-auto flex items-center gap-1.5">
              <Button
                size="sm"
                variant="ghost"
                disabled={forget.isPending}
                aria-label={t("knowledge.unanswered.leaveOf", { text: own.text })}
                onClick={() => forget.mutate(own.text)}
              >
                {t("knowledge.unanswered.leave")}
              </Button>
              <Button
                size="sm"
                variant="outline"
                aria-label={t("knowledge.unanswered.answerOf", { text: own.text })}
                onClick={() => setAnswering(own.text)}
              >
                {t("knowledge.unanswered.answer")}
              </Button>
            </div>
          </li>
        ))}
      </ul>
      {searches.length > FIRST && !all ? (
        <Button size="sm" variant="ghost" onClick={() => setAll(true)}>
          {t("knowledge.unanswered.all", { count: searches.length })}
        </Button>
      ) : null}
      {answering !== null ? (
        <MemoryDialog
          title={t("knowledge.memory.new")}
          about={t("knowledge.unanswered.about", { text: answering })}
          memory={NEW_MEMORY}
          saving={save.isPending}
          onSave={(words, owner = NEW_MEMORY.owner) =>
            save.mutate(
              { id: null, memory: { ...words, owner } },
              {
                onSuccess: () => {
                  forget.mutate(answering);
                  setAnswering(null);
                },
              },
            )
          }
          onClose={() => setAnswering(null)}
        />
      ) : null}
    </section>
  );
}
