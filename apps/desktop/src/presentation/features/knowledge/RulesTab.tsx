import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { RuleWriteInput } from "@/application/ports/knowledgeGateway";
import { useCreateRule } from "@/application/useCases/knowledge/useCreateRule";
import { useDeleteRule } from "@/application/useCases/knowledge/useDeleteRule";
import { useRules } from "@/application/useCases/knowledge/useRules";
import { useUpdateRule } from "@/application/useCases/knowledge/useUpdateRule";
import type { ProjectRule } from "@/domain/knowledge/rule";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { KnowledgeTabShell } from "@/presentation/features/knowledge/KnowledgeTabShell";
import { RuleDialog } from "@/presentation/features/knowledge/RuleDialog";

export function RulesTab({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useRules(projectId);
  const createMutation = useCreateRule(projectId);
  const updateMutation = useUpdateRule(projectId);
  const deleteMutation = useDeleteRule(projectId);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<ProjectRule | null>(null);
  const [form, setForm] = useState<RuleWriteInput>({
    name: "",
    description: "",
    severity: "info",
    scope: "project",
    pattern: "",
  });

  function openCreate() {
    setEditing(null);
    setForm({ name: "", description: "", severity: "info", scope: "project", pattern: "" });
    setOpen(true);
  }

  function openEdit(rule: ProjectRule) {
    setEditing(rule);
    setForm({
      name: rule.name,
      description: rule.description,
      severity: rule.severity,
      scope: rule.scope,
      pattern: rule.pattern,
    });
    setOpen(true);
  }

  async function save() {
    if (editing) {
      await updateMutation.mutateAsync({ ruleId: editing.id, input: form });
    } else {
      await createMutation.mutateAsync(form);
    }
    setOpen(false);
  }

  return (
    <KnowledgeTabShell
      loading={query.isLoading}
      error={query.isError}
      empty={query.data?.length === 0}
      onCreate={openCreate}
      createLabel={t("knowledge.create.rule")}
      emptyLabel={t("knowledge.empty.rules")}
    >
      <ul className="space-y-2">
        {query.data?.map((rule) => (
          <li key={rule.id}>
            <Card className="gap-2 border-border px-4 py-3 shadow-xs">
              <div className="flex items-start justify-between gap-2">
                <p className="text-sm font-semibold">{rule.name}</p>
                <Badge variant="outline">{t(`knowledge.rule.severity.${rule.severity}`)}</Badge>
              </div>
              <p className="text-xs text-muted-foreground">{rule.pattern}</p>
              <div className="flex gap-2">
                <Button variant="outline" size="xs" onClick={() => openEdit(rule)}>
                  {t("knowledge.edit")}
                </Button>
                <Button
                  variant="destructive"
                  size="xs"
                  onClick={() => void deleteMutation.mutateAsync(rule.id)}
                >
                  {t("action.delete")}
                </Button>
              </div>
            </Card>
          </li>
        ))}
      </ul>
      <RuleDialog
        open={open}
        setOpen={setOpen}
        editing={Boolean(editing)}
        form={form}
        setForm={setForm}
        onSave={save}
      />
    </KnowledgeTabShell>
  );
}
