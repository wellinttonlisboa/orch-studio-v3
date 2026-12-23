import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { MemoryWriteInput } from "@/application/ports/knowledgeGateway";
import { useCreateMemory } from "@/application/useCases/knowledge/useCreateMemory";
import { useDeleteMemory } from "@/application/useCases/knowledge/useDeleteMemory";
import { useMemories } from "@/application/useCases/knowledge/useMemories";
import { useUpdateMemory } from "@/application/useCases/knowledge/useUpdateMemory";
import type { ProjectMemory } from "@/domain/knowledge/memory";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { Input } from "@/presentation/components/ui/input";
import { KnowledgeField } from "@/presentation/features/knowledge/KnowledgeField";
import { KnowledgeTabShell } from "@/presentation/features/knowledge/KnowledgeTabShell";
import { MemoryDialog } from "@/presentation/features/knowledge/MemoryDialog";

export function MemoriesTab({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const [tagFilter, setTagFilter] = useState("");
  const query = useMemories(projectId, tagFilter);
  const createMutation = useCreateMemory(projectId);
  const updateMutation = useUpdateMemory(projectId);
  const deleteMutation = useDeleteMemory(projectId);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<ProjectMemory | null>(null);
  const [form, setForm] = useState({ title: "", content: "", tags: "", source: "", kind: "note" });

  function openCreate() {
    setEditing(null);
    setForm({ title: "", content: "", tags: "", source: "", kind: "note" });
    setOpen(true);
  }

  function openEdit(memory: ProjectMemory) {
    setEditing(memory);
    setForm({
      title: memory.title,
      content: memory.content,
      tags: memory.tags.join(", "),
      source: memory.source,
      kind: memory.kind,
    });
    setOpen(true);
  }

  function toMemoryInput(): MemoryWriteInput {
    return {
      title: form.title.trim(),
      content: form.content.trim(),
      tags: form.tags
        .split(",")
        .map((t) => t.trim())
        .filter(Boolean),
      source: form.source.trim(),
      kind: form.kind.trim() || "note",
    };
  }

  async function save() {
    const input = toMemoryInput();
    if (editing) {
      await updateMutation.mutateAsync({ memoryId: editing.id, input });
    } else {
      await createMutation.mutateAsync(input);
    }
    setOpen(false);
  }

  return (
    <div className="space-y-4">
      <KnowledgeField label={t("knowledge.field.tagFilter")} id="memory-tag-filter">
        <Input
          id="memory-tag-filter"
          value={tagFilter}
          onChange={(e) => setTagFilter(e.target.value)}
          placeholder={t("knowledge.field.tags")}
        />
      </KnowledgeField>
      <KnowledgeTabShell
        loading={query.isLoading}
        error={query.isError}
        empty={query.data?.length === 0}
        onCreate={openCreate}
        createLabel={t("knowledge.create.memory")}
        emptyLabel={t("knowledge.empty.memories")}
      >
        <ul className="space-y-2">
          {query.data?.map((memory) => (
            <li key={memory.id}>
              <Card className="gap-2 border-border px-4 py-3 shadow-xs">
                <p className="text-sm font-semibold">{memory.title}</p>
                <p className="line-clamp-2 text-xs text-muted-foreground">{memory.content}</p>
                {memory.tags.length > 0 ? (
                  <div className="flex flex-wrap gap-1">
                    {memory.tags.map((tag) => (
                      <Badge key={tag} variant="secondary">
                        {tag}
                      </Badge>
                    ))}
                  </div>
                ) : null}
                <div className="flex gap-2">
                  <Button variant="outline" size="xs" onClick={() => openEdit(memory)}>
                    {t("knowledge.edit")}
                  </Button>
                  <Button
                    variant="destructive"
                    size="xs"
                    onClick={() => void deleteMutation.mutateAsync(memory.id)}
                  >
                    {t("action.delete")}
                  </Button>
                </div>
              </Card>
            </li>
          ))}
        </ul>
      </KnowledgeTabShell>
      <MemoryDialog
        open={open}
        setOpen={setOpen}
        editing={Boolean(editing)}
        form={form}
        setForm={setForm}
        onSave={save}
      />
    </div>
  );
}
