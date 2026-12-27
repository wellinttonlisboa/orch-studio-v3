import { GitBranch, Monitor } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Memory } from "@/domain/knowledge/memory";
import { KindLabel } from "@/presentation/features/knowledge/KindLabel";
import { cn } from "@/presentation/lib/cn";

type MemoryRowProps = { memory: Memory; picked: boolean; onPick: () => void };

/** A memory in the list. */
export function MemoryRow({ memory, picked, onPick }: MemoryRowProps) {
  const { t } = useTranslation();
  const Owner = memory.owner === "team" ? GitBranch : Monitor;
  return (
    <button
      type="button"
      aria-pressed={picked}
      data-testid={`memory-${memory.id}`}
      className={cn(
        "grid w-full gap-x-3 gap-y-0.5 border-l-[3px] border-l-transparent px-3 py-3 text-left hover:bg-surface-interactive/60 sm:grid-cols-[88px_minmax(0,1fr)_auto]",
        picked && "border-l-accent-brand bg-surface-interactive",
      )}
      onClick={onPick}
    >
      <KindLabel piece={{ source: "memory", kind: memory.kind }} className="leading-5" />
      <span className="line-clamp-2 min-w-0 text-sm break-words">{memory.text}</span>
      <span className="flex items-center gap-1.5 self-start text-[13px] leading-5 text-text-secondary">
        <Owner className="size-3" role="img" aria-label={t(`actions.of.${memory.owner}`)} />
        {t("knowledge.memory.times", { count: memory.times })}
      </span>
    </button>
  );
}
