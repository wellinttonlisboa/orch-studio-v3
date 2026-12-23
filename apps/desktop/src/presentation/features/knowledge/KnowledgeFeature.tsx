import { type Dispatch, type ReactNode, type SetStateAction, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  AdrWriteInput,
  MemoryWriteInput,
  RuleWriteInput,
} from "@/application/ports/knowledgeGateway";
import { useAdrs } from "@/application/useCases/knowledge/useAdrs";
import { useCreateAdr } from "@/application/useCases/knowledge/useCreateAdr";
import { useCreateMemory } from "@/application/useCases/knowledge/useCreateMemory";
import { useCreateRule } from "@/application/useCases/knowledge/useCreateRule";
import { useDeleteAdr } from "@/application/useCases/knowledge/useDeleteAdr";
import { useDeleteMemory } from "@/application/useCases/knowledge/useDeleteMemory";
import { useDeleteRule } from "@/application/useCases/knowledge/useDeleteRule";
import { useMemories } from "@/application/useCases/knowledge/useMemories";
import { useRules } from "@/application/useCases/knowledge/useRules";
import { useUpdateAdr } from "@/application/useCases/knowledge/useUpdateAdr";
import { useUpdateMemory } from "@/application/useCases/knowledge/useUpdateMemory";
import { useUpdateRule } from "@/application/useCases/knowledge/useUpdateRule";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { Adr } from "@/domain/knowledge/adr";
import { type AdrStatus, adrStatuses } from "@/domain/knowledge/adrStatus";
import type { ProjectMemory } from "@/domain/knowledge/memory";
import type { ProjectRule } from "@/domain/knowledge/rule";
import { type RuleScope, ruleScopes } from "@/domain/knowledge/ruleScope";
import { type RuleSeverity, ruleSeverities } from "@/domain/knowledge/ruleSeverity";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { Textarea } from "@/presentation/components/ui/textarea";

function ProjectRequired({ messageKey }: { messageKey: string }) {
  const { t } = useTranslation();
  return (
    <Empty className="border border-dashed">
      <EmptyHeader>
        <EmptyTitle>{t(messageKey)}</EmptyTitle>
      </EmptyHeader>
    </Empty>
  );
}

function AdrsTab({ projectId }: { projectId: string }) {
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
    <TabShell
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
    </TabShell>
  );
}

function AdrDialog({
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
          <Field label={t("knowledge.field.title")} id="adr-title">
            <Input
              id="adr-title"
              value={form.title}
              onChange={(e) => setForm((f) => ({ ...f, title: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.context")} id="adr-context">
            <Textarea
              id="adr-context"
              value={form.context}
              onChange={(e) => setForm((f) => ({ ...f, context: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.decision")} id="adr-decision">
            <Textarea
              id="adr-decision"
              value={form.decision}
              onChange={(e) => setForm((f) => ({ ...f, decision: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.consequences")} id="adr-consequences">
            <Textarea
              id="adr-consequences"
              value={form.consequences}
              onChange={(e) => setForm((f) => ({ ...f, consequences: e.target.value }))}
            />
          </Field>
          {editing ? (
            <Field label={t("knowledge.field.status")} id="adr-status">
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
            </Field>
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

function RulesTab({ projectId }: { projectId: string }) {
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
    <TabShell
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
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {editing ? t("knowledge.edit.rule") : t("knowledge.create.rule")}
            </DialogTitle>
          </DialogHeader>
          <h3 className="sr-only">{t("knowledge.field.title")}</h3>
          <Field label={t("knowledge.field.title")} id="rule-title">
            <Input
              id="rule-title"
              value={form.name}
              onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.description")} id="rule-desc">
            <Textarea
              id="rule-desc"
              value={form.description}
              onChange={(e) => setForm((f) => ({ ...f, description: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.severity")} id="rule-severity">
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
          </Field>
          <Field label={t("knowledge.field.scope")} id="rule-scope">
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
          </Field>
          <Field label={t("knowledge.field.pattern")} id="rule-pattern">
            <Input
              id="rule-pattern"
              value={form.pattern}
              onChange={(e) => setForm((f) => ({ ...f, pattern: e.target.value }))}
            />
          </Field>
          <DialogFooter>
            <Button variant="outline" onClick={() => setOpen(false)}>
              {t("action.cancel")}
            </Button>
            <Button onClick={() => void save()} disabled={!form.name.trim()}>
              {t("action.save")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </TabShell>
  );
}

function MemoriesTab({ projectId }: { projectId: string }) {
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
      <Field label={t("knowledge.field.tagFilter")} id="memory-tag-filter">
        <Input
          id="memory-tag-filter"
          value={tagFilter}
          onChange={(e) => setTagFilter(e.target.value)}
          placeholder={t("knowledge.field.tags")}
        />
      </Field>
      <TabShell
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
      </TabShell>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {editing ? t("knowledge.edit.memory") : t("knowledge.create.memory")}
            </DialogTitle>
          </DialogHeader>
          <Field label={t("knowledge.field.title")} id="memory-title">
            <Input
              id="memory-title"
              value={form.title}
              onChange={(e) => setForm((f) => ({ ...f, title: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.content")} id="memory-content">
            <Textarea
              id="memory-content"
              value={form.content}
              onChange={(e) => setForm((f) => ({ ...f, content: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.tags")} id="memory-tags">
            <Input
              id="memory-tags"
              value={form.tags}
              onChange={(e) => setForm((f) => ({ ...f, tags: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.source")} id="memory-source">
            <Input
              id="memory-source"
              value={form.source}
              onChange={(e) => setForm((f) => ({ ...f, source: e.target.value }))}
            />
          </Field>
          <Field label={t("knowledge.field.kind")} id="memory-kind">
            <Input
              id="memory-kind"
              value={form.kind}
              onChange={(e) => setForm((f) => ({ ...f, kind: e.target.value }))}
            />
          </Field>
          <DialogFooter>
            <Button variant="outline" onClick={() => setOpen(false)}>
              {t("action.cancel")}
            </Button>
            <Button onClick={() => void save()} disabled={!form.title.trim()}>
              {t("action.save")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

function Field({ label, id, children }: { label: string; id: string; children: ReactNode }) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>{label}</Label>
      {children}
    </div>
  );
}

function TabShell({
  children,
  loading,
  error,
  empty,
  onCreate,
  createLabel,
  emptyLabel,
}: {
  children: ReactNode;
  loading: boolean;
  error: boolean;
  empty?: boolean;
  onCreate: () => void;
  createLabel: string;
  emptyLabel: string;
}) {
  const { t } = useTranslation();
  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <Button variant="outline" size="sm" animatedIcon="plus" onClick={onCreate}>
          {createLabel}
        </Button>
      </div>
      {loading ? <p className="text-sm text-muted-foreground">{t("state.loading")}</p> : null}
      {error ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
      {empty ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{emptyLabel}</EmptyTitle>
            <EmptyDescription>{t("knowledge.section.subtitle")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : null}
      {children}
    </div>
  );
}

export function KnowledgeFeature() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const [tab, setTab] = useState("adrs");

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <PanelHeader
        title={t("knowledge.section.title")}
        description={t("knowledge.section.subtitle")}
      />
      {!activeProjectId ? <ProjectRequired messageKey="knowledge.empty.project" /> : null}
      {activeProjectId ? (
        <Tabs value={tab} onValueChange={setTab}>
          <TabsList>
            <TabsTrigger value="adrs">{t("knowledge.tab.adrs")}</TabsTrigger>
            <TabsTrigger value="rules">{t("knowledge.tab.rules")}</TabsTrigger>
            <TabsTrigger value="memories">{t("knowledge.tab.memories")}</TabsTrigger>
          </TabsList>
          <TabsContent value="adrs" className="mt-4">
            <AdrsTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="rules" className="mt-4">
            <RulesTab projectId={activeProjectId} />
          </TabsContent>
          <TabsContent value="memories" className="mt-4">
            <MemoriesTab projectId={activeProjectId} />
          </TabsContent>
        </Tabs>
      ) : null}
    </section>
  );
}
