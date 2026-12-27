import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveMemory } from "@/application/useCases/knowledge/useSaveMemory";
import {
  MEMORY_KINDS,
  type MemoryDraft,
  type MemoryKind,
  type MemoryOwner,
} from "@/domain/knowledge/memory";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Textarea } from "@/presentation/components/ui/textarea";

const OWNERS: MemoryOwner[] = ["team", "person"];

type MemoryDialogProps = {
  projectId: string;
  /** Null for a new one. */
  id: string | null;
  memory: MemoryDraft;
  onClose: (savedId: string | null) => void;
};

/** Form of a memory. */
export function MemoryDialog({ projectId, id, memory, onClose }: MemoryDialogProps) {
  const { t } = useTranslation();
  const textId = useId();
  const save = useSaveMemory(projectId);
  const [draft, setDraft] = useState(memory);
  const change = (own: Partial<MemoryDraft>) => setDraft({ ...draft, ...own });
  const text = draft.text.trim();
  const ready = text !== "" && !save.isPending;
  return (
    <Dialog open onOpenChange={(open) => !open && onClose(null)}>
      <DialogContent data-testid="memory-form">
        <form
          className="space-y-4"
          onSubmit={(event) => {
            event.preventDefault();
            if (ready) {
              save.mutate({ id, memory: { ...draft, text } }, { onSuccess: onClose });
            }
          }}
        >
          <DialogHeader>
            <DialogTitle>
              {t(id === null ? "knowledge.memory.new" : "knowledge.memory.edit")}
            </DialogTitle>
            <DialogDescription>{t("knowledge.memory.hint")}</DialogDescription>
          </DialogHeader>
          <div className="space-y-1.5">
            <Label htmlFor={textId}>{t("knowledge.memory.text")}</Label>
            <Textarea
              id={textId}
              rows={4}
              placeholder={t("knowledge.memory.example")}
              value={draft.text}
              onChange={(event) => change({ text: event.target.value })}
              data-testid="memory-text"
            />
          </div>
          <div className="space-y-1.5">
            <p className="text-sm font-medium">{t("knowledge.memory.kind")}</p>
            <Segmented<MemoryKind>
              label={t("knowledge.memory.kind")}
              value={draft.kind}
              onChange={(kind) => change({ kind })}
              options={MEMORY_KINDS.map((value) => ({
                value,
                label: t(`knowledge.kind.${value}`),
              }))}
              data-testid="memory-kind"
            />
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <div className="flex-1 space-y-0.5">
              <p className="text-sm font-medium">{t("knowledge.memory.owner")}</p>
              <p className="text-[13px] text-text-secondary">
                {t(`actions.ownerText.${draft.owner}`)}
              </p>
            </div>
            <Segmented<MemoryOwner>
              label={t("knowledge.memory.owner")}
              value={draft.owner}
              onChange={(owner) => change({ owner })}
              options={OWNERS.map((value) => ({ value, label: t(`actions.owner.${value}`) }))}
              data-testid="memory-owner"
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onClose(null)}>
              {t("common.cancel")}
            </Button>
            <Button type="submit" disabled={!ready} data-testid="memory-save">
              {t("knowledge.memory.keep")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
