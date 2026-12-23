import type { Dispatch, SetStateAction } from "react";
import { useTranslation } from "react-i18next";
import type { AdrWriteInput } from "@/application/ports/knowledgeGateway";
import { type AdrStatus, adrStatuses } from "@/domain/knowledge/adrStatus";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { Textarea } from "@/presentation/components/ui/textarea";
import { KnowledgeField } from "@/presentation/features/knowledge/KnowledgeField";

export function AdrDialog({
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
  form: AdrWriteInput;
  setForm: Dispatch<SetStateAction<AdrWriteInput>>;
  onSave: () => void;
}) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>{editing ? t("knowledge.edit.adr") : t("knowledge.create.adr")}</DialogTitle>
        </DialogHeader>
        <div className="space-y-3">
          <KnowledgeField label={t("knowledge.field.title")} id="adr-title">
            <Input
              id="adr-title"
              value={form.title}
              onChange={(e) => setForm((f) => ({ ...f, title: e.target.value }))}
            />
          </KnowledgeField>
          <KnowledgeField label={t("knowledge.field.context")} id="adr-context">
            <Textarea
              id="adr-context"
              value={form.context}
              onChange={(e) => setForm((f) => ({ ...f, context: e.target.value }))}
            />
          </KnowledgeField>
          <KnowledgeField label={t("knowledge.field.decision")} id="adr-decision">
            <Textarea
              id="adr-decision"
              value={form.decision}
              onChange={(e) => setForm((f) => ({ ...f, decision: e.target.value }))}
            />
          </KnowledgeField>
          <KnowledgeField label={t("knowledge.field.consequences")} id="adr-consequences">
            <Textarea
              id="adr-consequences"
              value={form.consequences}
              onChange={(e) => setForm((f) => ({ ...f, consequences: e.target.value }))}
            />
          </KnowledgeField>
          {editing ? (
            <KnowledgeField label={t("knowledge.field.status")} id="adr-status">
              <Select
                value={form.status}
                onValueChange={(v) => setForm((f) => ({ ...f, status: v as AdrStatus }))}
              >
                <SelectTrigger id="adr-status">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {adrStatuses.map((status) => (
                    <SelectItem key={status} value={status}>
                      {t(`knowledge.adr.status.${status}`)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </KnowledgeField>
          ) : null}
        </div>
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
