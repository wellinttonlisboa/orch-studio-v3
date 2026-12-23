import type { Dispatch, SetStateAction } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Textarea } from "@/presentation/components/ui/textarea";
import { KnowledgeField } from "@/presentation/features/knowledge/KnowledgeField";

export type MemoryFormState = {
  title: string;
  content: string;
  tags: string;
  source: string;
  kind: string;
};

export function MemoryDialog({
  open,
  setOpen,
  editing,
  form,
  setForm,
  onSave,
}: {
  open: boolean;
  setOpen: (v: boolean) => void;
  editing: boolean;
  form: MemoryFormState;
  setForm: Dispatch<SetStateAction<MemoryFormState>>;
  onSave: () => void;
}) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {editing ? t("knowledge.edit.memory") : t("knowledge.create.memory")}
          </DialogTitle>
        </DialogHeader>
        <KnowledgeField label={t("knowledge.field.title")} id="memory-title">
          <Input
            id="memory-title"
            value={form.title}
            onChange={(e) => setForm((f) => ({ ...f, title: e.target.value }))}
          />
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.content")} id="memory-content">
          <Textarea
            id="memory-content"
            value={form.content}
            onChange={(e) => setForm((f) => ({ ...f, content: e.target.value }))}
          />
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.tags")} id="memory-tags">
          <Input
            id="memory-tags"
            value={form.tags}
            onChange={(e) => setForm((f) => ({ ...f, tags: e.target.value }))}
          />
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.source")} id="memory-source">
          <Input
            id="memory-source"
            value={form.source}
            onChange={(e) => setForm((f) => ({ ...f, source: e.target.value }))}
          />
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.kind")} id="memory-kind">
          <Input
            id="memory-kind"
            value={form.kind}
            onChange={(e) => setForm((f) => ({ ...f, kind: e.target.value }))}
          />
        </KnowledgeField>
        <DialogFooter>
          <Button variant="outline" onClick={() => setOpen(false)}>
            {t("action.cancel")}
          </Button>
          <Button onClick={() => void onSave()} disabled={!form.title.trim()}>
            {t("action.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
