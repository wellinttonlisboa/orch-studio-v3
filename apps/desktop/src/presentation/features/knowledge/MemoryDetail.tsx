import { Link } from "@tanstack/react-router";
import { List, MessageSquare, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useDeleteMemory } from "@/application/useCases/knowledge/useDeleteMemory";
import { useSaveMemory } from "@/application/useCases/knowledge/useSaveMemory";
import type { Memory, MemoryOwner, MemoryUse } from "@/domain/knowledge/memory";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { KindLabel } from "@/presentation/features/knowledge/KindLabel";
import { useDeletedToast } from "@/presentation/features/settings/useDeletedToast";
import { useFormats } from "@/presentation/hooks/useFormats";

const LINK = "min-w-0 flex-1 truncate hover:underline underline-offset-4";

type MemoryDetailProps = {
  projectId: string;
  memory: Memory;
  onEdit: () => void;
  onClose: () => void;
};

/** All of a memory: what it says, where it was of use, and who has it. */
export function MemoryDetail({ projectId, memory, onEdit, onClose }: MemoryDetailProps) {
  const { t } = useTranslation();
  const save = useSaveMemory(projectId);
  const remove = useDeleteMemory(projectId);
  const deleted = useDeletedToast();
  const { id, owner, kind, text, uses } = memory;
  const busy = save.isPending || remove.isPending;
  return (
    <aside
      className="space-y-4 rounded-xl border border-border-hairline bg-surface-elevated p-4"
      aria-label={t("knowledge.memory.detail")}
      data-testid="memory-detail"
    >
      <header className="flex items-center justify-between gap-2">
        <KindLabel piece={{ source: "memory", kind }} />
        <Button size="icon-xs" variant="ghost" aria-label={t("common.close")} onClick={onClose}>
          <X aria-hidden />
        </Button>
      </header>
      <p className="text-[15px] leading-[22px] break-words whitespace-pre-wrap">{text}</p>
      <section className="space-y-2">
        <h3 className="text-[13px] font-medium text-text-secondary">
          {t("knowledge.memory.usedIn")}
        </h3>
        {uses.length === 0 ? (
          <p className="text-[13px] text-text-secondary">{t("knowledge.memory.neverUsed")}</p>
        ) : (
          <ul className="space-y-2">
            {uses.map((use) => (
              <li key={`${use.ownerKind}-${use.ownerId}`}>
                <Use use={use} />
              </li>
            ))}
          </ul>
        )}
      </section>
      <section className="space-y-2">
        <h3 className="text-[13px] font-medium text-text-secondary">
          {t("knowledge.memory.owner")}
        </h3>
        <div className="flex flex-wrap items-center gap-2.5">
          <Segmented<MemoryOwner>
            label={t("knowledge.memory.owner")}
            value={owner}
            onChange={(next) =>
              next !== owner && !busy && save.mutate({ id, memory: { owner: next, kind, text } })
            }
            options={[
              { value: "team", label: t("actions.owner.team") },
              { value: "person", label: t("actions.owner.person") },
            ]}
          />
          <span className="text-[13px] text-text-secondary">{t(`actions.ownerText.${owner}`)}</span>
        </div>
      </section>
      <footer className="flex justify-between border-t border-border-hairline pt-3">
        <Button size="sm" variant="outline" disabled={busy} onClick={onEdit}>
          {t("knowledge.memory.correct")}
        </Button>
        <Button
          size="sm"
          variant="ghost"
          className="text-status-rose"
          disabled={busy}
          onClick={() =>
            void deleted({
              told: t("knowledge.memory.forgotten"),
              remove: () => remove.mutateAsync(id),
              restore: () => save.mutate({ id: null, memory: { owner, kind, text } }),
            })
          }
        >
          {t("knowledge.memory.forget")}
        </Button>
      </footer>
    </aside>
  );
}

function Use({ use }: { use: MemoryUse }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const isCard = use.ownerKind === "card";
  const Icon = isCard ? List : MessageSquare;
  return (
    <span className="flex items-center gap-2 text-sm">
      <Icon className="size-3.5 shrink-0 text-text-secondary" aria-hidden />
      {use.title === null ? (
        <span className="flex-1 text-text-secondary">
          {t(`knowledge.memory.gone.${use.ownerKind}`)}
        </span>
      ) : isCard ? (
        <Link to="/board/$cardId" params={{ cardId: use.ownerId }} className={LINK}>
          {use.title}
        </Link>
      ) : (
        <Link to="/sessions/$sessionId" params={{ sessionId: use.ownerId }} className={LINK}>
          {use.title}
        </Link>
      )}
      <span className="shrink-0 text-[13px] text-text-secondary">
        {formats.day(use.lastAtUnixMs)}
      </span>
    </span>
  );
}
