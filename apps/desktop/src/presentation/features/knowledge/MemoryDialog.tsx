import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  MEMORY_KINDS,
  type MemoryDraft,
  type MemoryKind,
  type MemoryOwner,
  type MemoryWords,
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
  title: string;
  /** What it should answer, in place of the usual hint. */
  about?: string;
  memory: MemoryWords & { owner?: MemoryOwner };
  saving: boolean;
  /** Who has it only comes when it came in. */
  onSave: (words: MemoryWords, owner: MemoryOwner | undefined) => void;
  onClose: () => void;
};

/** Form of a memory. */
export function MemoryDialog({ title, about, memory, saving, onSave, onClose }: MemoryDialogProps) {
  const { t } = useTranslation();
  const textId = useId();
  const [{ kind, text: written, owner }, setDraft] = useState(memory);
  const text = written.trim();
  const ready = text !== "" && !saving;
  const change = (own: Partial<MemoryDraft>) => setDraft((before) => ({ ...before, ...own }));
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent data-testid="memory-form">
        <form
          className="space-y-4"
          onSubmit={(event) => {
            event.preventDefault();
            if (ready) {
              onSave({ kind, text }, owner);
            }
          }}
        >
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
            <DialogDescription>{about ?? t("knowledge.memory.hint")}</DialogDescription>
          </DialogHeader>
          <div className="space-y-1.5">
            <Label htmlFor={textId}>{t("knowledge.memory.text")}</Label>
            <Textarea
              id={textId}
              rows={4}
              placeholder={t("knowledge.memory.example")}
              value={written}
              onChange={(event) => change({ text: event.target.value })}
              data-testid="memory-text"
            />
          </div>
          <div className="space-y-1.5">
            <p className="text-sm font-medium">{t("knowledge.memory.kind")}</p>
            <Segmented<MemoryKind>
              label={t("knowledge.memory.kind")}
              value={kind}
              onChange={(kind) => change({ kind })}
              options={MEMORY_KINDS.map((value) => ({
                value,
                label: t(`knowledge.kind.${value}`),
              }))}
              data-testid="memory-kind"
            />
          </div>
          {owner ? (
            <div className="flex flex-wrap items-center gap-3">
              <div className="flex-1 space-y-0.5">
                <p className="text-sm font-medium">{t("knowledge.memory.owner")}</p>
                <p className="text-[13px] text-text-secondary">{t(`actions.ownerText.${owner}`)}</p>
              </div>
              <Segmented<MemoryOwner>
                label={t("knowledge.memory.owner")}
                value={owner}
                onChange={(owner) => change({ owner })}
                options={OWNERS.map((value) => ({ value, label: t(`actions.owner.${value}`) }))}
                data-testid="memory-owner"
              />
            </div>
          ) : null}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onClose()}>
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
