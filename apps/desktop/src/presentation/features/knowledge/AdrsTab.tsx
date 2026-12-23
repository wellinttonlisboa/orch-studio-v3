import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { AdrWriteInput } from "@/application/ports/knowledgeGateway";
import { useAdrs } from "@/application/useCases/knowledge/useAdrs";
import { useCreateAdr } from "@/application/useCases/knowledge/useCreateAdr";
import { useDeleteAdr } from "@/application/useCases/knowledge/useDeleteAdr";
import { useUpdateAdr } from "@/application/useCases/knowledge/useUpdateAdr";
import type { Adr } from "@/domain/knowledge/adr";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { AdrDialog } from "@/presentation/features/knowledge/AdrDialog";
import { KnowledgeTabShell } from "@/presentation/features/knowledge/KnowledgeTabShell";

export function AdrsTab({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useAdrs(projectId);
  const createMutation = useCreateAdr(projectId);
  const updateMutation = useUpdateAdr(projectId);
  const deleteMutation = useDeleteAdr(projectId);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<Adr | null>(null);
  const [form, setForm] = useState<AdrWriteInput>({
    title: "",
    context: "",
    decision: "",
    consequences: "",
    status: "proposed",
  });

  function openCreate() {
    setEditing(null);
    setForm({ title: "", context: "", decision: "", consequences: "", status: "proposed" });
    setOpen(true);
  }

  function openEdit(adr: Adr) {
    setEditing(adr);
    setForm({
      title: adr.title,
      context: adr.context,
      decision: adr.decision,
      consequences: adr.consequences,
      status: adr.status,
    });
    setOpen(true);
  }

  async function save() {
    if (editing) {
      await updateMutation.mutateAsync({ adrId: editing.id, input: form });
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
      createLabel={t("knowledge.create.adr")}
      emptyLabel={t("knowledge.empty.adrs")}
    >
      <ul className="space-y-2">
        {query.data?.map((adr) => (
          <li key={adr.id}>
            <Card className="gap-2 border-border px-4 py-3 shadow-xs">
              <div className="flex items-start justify-between gap-2">
                <p className="text-sm font-semibold">{adr.title}</p>
                <Badge variant="outline">{t(`knowledge.adr.status.${adr.status}`)}</Badge>
              </div>
              <p className="line-clamp-2 text-xs text-muted-foreground">{adr.decision}</p>
              <div className="flex gap-2">
                <Button variant="outline" size="xs" onClick={() => openEdit(adr)}>
                  {t("knowledge.edit")}
                </Button>
                <Button
                  variant="destructive"
                  size="xs"
                  onClick={() => void deleteMutation.mutateAsync(adr.id)}
                >
                  {t("action.delete")}
                </Button>
              </div>
            </Card>
          </li>
        ))}
      </ul>
      <AdrDialog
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
