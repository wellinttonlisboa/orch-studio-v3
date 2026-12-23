import type { Dispatch, SetStateAction } from "react";
import { useTranslation } from "react-i18next";
import type { RuleWriteInput } from "@/application/ports/knowledgeGateway";
import { type RuleScope, ruleScopes } from "@/domain/knowledge/ruleScope";
import { type RuleSeverity, ruleSeverities } from "@/domain/knowledge/ruleSeverity";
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

export function RuleDialog({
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
  form: RuleWriteInput;
  setForm: Dispatch<SetStateAction<RuleWriteInput>>;
  onSave: () => void;
}) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {editing ? t("knowledge.edit.rule") : t("knowledge.create.rule")}
          </DialogTitle>
        </DialogHeader>
        <h3 className="sr-only">{t("knowledge.field.title")}</h3>
        <KnowledgeField label={t("knowledge.field.title")} id="rule-title">
          <Input
            id="rule-title"
            value={form.name}
            onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
          />
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.description")} id="rule-desc">
          <Textarea
            id="rule-desc"
            value={form.description}
            onChange={(e) => setForm((f) => ({ ...f, description: e.target.value }))}
          />
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.severity")} id="rule-severity">
          <Select
            value={form.severity}
            onValueChange={(v) => setForm((f) => ({ ...f, severity: v as RuleSeverity }))}
          >
            <SelectTrigger id="rule-severity">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {ruleSeverities.map((s) => (
                <SelectItem key={s} value={s}>
                  {t(`knowledge.rule.severity.${s}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.scope")} id="rule-scope">
          <Select
            value={form.scope}
            onValueChange={(v) => setForm((f) => ({ ...f, scope: v as RuleScope }))}
          >
            <SelectTrigger id="rule-scope">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {ruleScopes.map((s) => (
                <SelectItem key={s} value={s}>
                  {t(`knowledge.rule.scope.${s}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </KnowledgeField>
        <KnowledgeField label={t("knowledge.field.pattern")} id="rule-pattern">
          <Input
            id="rule-pattern"
            value={form.pattern}
            onChange={(e) => setForm((f) => ({ ...f, pattern: e.target.value }))}
          />
        </KnowledgeField>
        <DialogFooter>
          <Button variant="outline" onClick={() => setOpen(false)}>
            {t("action.cancel")}
          </Button>
          <Button onClick={() => void onSave()} disabled={!form.name.trim()}>
            {t("action.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
