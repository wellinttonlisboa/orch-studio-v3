import { Check } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { MergeConflict } from "@/domain/agentSession/copyMerge";
import { CodeLines } from "@/presentation/features/sessions/merge/CodeLines";

type ConflictResultProps = {
  conflict: MergeConflict;
  text: string;
  /** Where the lines came from. */
  origin: string;
  actions: ReactNode;
};

/** The file as it stays, in the place of a conflict. */
export function ConflictResult({ conflict, text, origin, actions }: ConflictResultProps) {
  const { t } = useTranslation();
  return (
    <section
      aria-label={t("sessions.merge.result")}
      className="overflow-hidden rounded-xl border border-status-emerald/40 bg-surface-canvas"
    >
      <div className="flex flex-wrap items-center gap-2.5 bg-status-emerald/8 px-3 py-2">
        <Check className="size-4 shrink-0 text-status-emerald" aria-hidden />
        <div className="min-w-0 flex-1">
          <h4 className="text-[13px] font-semibold">{t("sessions.merge.result")}</h4>
          <p className="text-xs text-text-secondary">{origin}</p>
        </div>
        <div className="flex gap-2">{actions}</div>
      </div>
      <CodeLines
        above={conflict.above}
        text={text}
        below={conflict.below}
        line={conflict.line}
        tone="result"
      />
      {text === "" ? (
        <p className="px-3 pb-2 text-xs text-text-secondary">{t("sessions.merge.noLines")}</p>
      ) : null}
    </section>
  );
}
