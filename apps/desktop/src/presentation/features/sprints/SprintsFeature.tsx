import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { CreateSprintInput, UpdateSprintInput } from "@/application/ports/sprintGateway";
import { useCreateSprint } from "@/application/useCases/sprints/useCreateSprint";
import { useDeleteSprint } from "@/application/useCases/sprints/useDeleteSprint";
import { useSprintReport } from "@/application/useCases/sprints/useSprintReport";
import { useSprints } from "@/application/useCases/sprints/useSprints";
import { useUpdateSprint } from "@/application/useCases/sprints/useUpdateSprint";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { Sprint } from "@/domain/sprints/sprint";
import type { SprintScope } from "@/domain/sprints/sprintScope";
import { type SprintStatus, sprintStatuses } from "@/domain/sprints/sprintStatus";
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
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Progress } from "@/presentation/components/ui/progress";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { dateInputToUnixMs, unixMsToDateInput } from "@/presentation/lib/dateInput";

type SprintFormState = {
  name: string;
  goal: string;
  startDate: string;
  endDate: string;
  status: SprintStatus;
};

const defaultForm = (): SprintFormState => ({
  name: "",
  goal: "",
  startDate: unixMsToDateInput(Date.now()),
  endDate: "",
  status: "planned",
});

function sprintToForm(sprint: Sprint): SprintFormState {
  return {
    name: sprint.name,
    goal: sprint.goal,
    startDate: unixMsToDateInput(sprint.startDateUnixMs),
    endDate: sprint.endDateUnixMs ? unixMsToDateInput(sprint.endDateUnixMs) : "",
    status: sprint.status,
  };
}

function formToInput(form: SprintFormState): CreateSprintInput {
  return {
    name: form.name.trim(),
    goal: form.goal.trim(),
    startDateUnixMs: dateInputToUnixMs(form.startDate),
    endDateUnixMs: form.endDate.trim() ? dateInputToUnixMs(form.endDate) : null,
  };
}

function SprintScopePanel({ scope }: { scope: SprintScope }) {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const projectId = scope === "project" ? activeProjectId : null;
  const sprintsQuery = useSprints(scope, projectId);
  const createMutation = useCreateSprint(scope, projectId);
  const updateMutation = useUpdateSprint(scope, projectId);
  const deleteMutation = useDeleteSprint(scope, projectId);

  const [dialogOpen, setDialogOpen] = useState(false);
  const [editing, setEditing] = useState<Sprint | null>(null);
  const [form, setForm] = useState<SprintFormState>(defaultForm);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const reportQuery = useSprintReport(scope, projectId, selectedId);

  const needsProject = scope === "project" && !projectId;

  function openCreate() {
    setEditing(null);
    setForm(defaultForm());
    setDialogOpen(true);
  }

  function openEdit(sprint: Sprint) {
    setEditing(sprint);
    setForm(sprintToForm(sprint));
    setDialogOpen(true);
  }

  async function submitForm() {
    const input = formToInput(form);
    if (editing) {
      const update: UpdateSprintInput = { ...input, status: form.status };
      await updateMutation.mutateAsync({ sprintId: editing.id, input: update });
    } else {
      await createMutation.mutateAsync(input);
    }
    setDialogOpen(false);
  }

  async function archiveSprint(sprint: Sprint) {
    const input: UpdateSprintInput = {
      ...formToInput(sprintToForm(sprint)),
      status: "archived",
    };
    await updateMutation.mutateAsync({ sprintId: sprint.id, input });
  }

  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <Button
          variant="outline"
          size="sm"
          animatedIcon="plus"
          onClick={openCreate}
          disabled={needsProject}
        >
          {t("sprints.create")}
        </Button>
      </div>

      {needsProject ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{t("sprints.empty.project")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      ) : null}

      {sprintsQuery.isLoading ? (
        <p className="text-sm text-muted-foreground">{t("state.loading")}</p>
      ) : null}
      {sprintsQuery.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}

      {sprintsQuery.data && sprintsQuery.data.length === 0 && !needsProject ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{t("sprints.empty")}</EmptyTitle>
            <EmptyDescription>{t("sprints.section.subtitle")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button animatedIcon="plus" onClick={openCreate}>
              {t("sprints.create")}
            </Button>
          </EmptyContent>
        </Empty>
      ) : null}

      <ul className="grid gap-3 md:grid-cols-2">
        {sprintsQuery.data?.map((sprint) => (
          <li key={sprint.id}>
            <Card
              className={`gap-3 border-border px-4 py-4 shadow-xs ${selectedId === sprint.id ? "ring-2 ring-primary/40" : ""}`}
            >
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0 space-y-1">
                  <h3 className="truncate text-sm font-semibold">{sprint.name}</h3>
                  <p className="line-clamp-2 text-xs text-muted-foreground">{sprint.goal}</p>
                </div>
                <Badge variant="outline" className="shrink-0 uppercase">
                  {t(`sprints.status.${sprint.status}`)}
                </Badge>
              </div>
              <p className="text-xs text-muted-foreground">
                {unixMsToDateInput(sprint.startDateUnixMs)}
                {sprint.endDateUnixMs ? ` → ${unixMsToDateInput(sprint.endDateUnixMs)}` : ""}
              </p>
              <div className="flex flex-wrap gap-2">
                <Button
                  variant="outline"
                  size="xs"
                  onClick={() => setSelectedId(sprint.id)}
                  aria-pressed={selectedId === sprint.id}
                >
                  {t("sprints.report.title")}
                </Button>
                <Button variant="outline" size="xs" onClick={() => openEdit(sprint)}>
                  {t("sprints.edit")}
                </Button>
                {sprint.status !== "archived" ? (
                  <Button variant="outline" size="xs" onClick={() => void archiveSprint(sprint)}>
                    {t("sprints.archive")}
                  </Button>
                ) : null}
                <Button
                  variant="destructive"
                  size="xs"
                  onClick={() => void deleteMutation.mutateAsync(sprint.id)}
                >
                  {t("action.delete")}
                </Button>
              </div>
            </Card>
          </li>
        ))}
      </ul>

      {selectedId && reportQuery.data ? (
        <Card className="gap-3 border-border px-4 py-4 shadow-sm">
          <h4 className="text-sm font-semibold">{t("sprints.report.title")}</h4>
          <p className="text-sm text-muted-foreground">
            {t("sprints.report.totalCards", { count: reportQuery.data.totalLinkedCards })}
          </p>
          <Progress
            value={Math.round(reportQuery.data.completionRatio * 100)}
            aria-label={t("sprints.report.completion", {
              percent: Math.round(reportQuery.data.completionRatio * 100),
            })}
          />
          <p className="text-sm font-medium">
            {t("sprints.report.completion", {
              percent: Math.round(reportQuery.data.completionRatio * 100),
            })}
          </p>
        </Card>
      ) : null}

      <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{editing ? t("sprints.edit") : t("sprints.create")}</DialogTitle>
          </DialogHeader>
          <Card className="gap-4 border-0 bg-transparent px-0 py-0 shadow-none">
            <div className="space-y-2">
              <Label htmlFor="sprint-name">{t("sprints.field.name")}</Label>
              <Input
                id="sprint-name"
                value={form.name}
                onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="sprint-goal">{t("sprints.field.goal")}</Label>
              <Input
                id="sprint-goal"
                value={form.goal}
                onChange={(e) => setForm((f) => ({ ...f, goal: e.target.value }))}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="sprint-start">{t("sprints.field.startDate")}</Label>
              <Input
                id="sprint-start"
                type="date"
                value={form.startDate}
                onChange={(e) => setForm((f) => ({ ...f, startDate: e.target.value }))}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="sprint-end">{t("sprints.field.endDate")}</Label>
              <Input
                id="sprint-end"
                type="date"
                value={form.endDate}
                onChange={(e) => setForm((f) => ({ ...f, endDate: e.target.value }))}
              />
            </div>
            {editing ? (
              <div className="space-y-2">
                <Label>{t("sprints.field.status")}</Label>
                <Select
                  value={form.status}
                  onValueChange={(value) =>
                    setForm((f) => ({ ...f, status: value as SprintStatus }))
                  }
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {sprintStatuses.map((status) => (
                      <SelectItem key={status} value={status}>
                        {t(`sprints.status.${status}`)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
            ) : null}
          </Card>
          <DialogFooter>
            <Button variant="outline" onClick={() => setDialogOpen(false)}>
              {t("action.cancel")}
            </Button>
            <Button
              disabled={!form.name.trim() || createMutation.isPending || updateMutation.isPending}
              onClick={() => void submitForm()}
            >
              {t("action.save")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

export function SprintsFeature() {
  const { t } = useTranslation();
  const [tab, setTab] = useState<SprintScope>("project");

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <PanelHeader title={t("sprints.section.title")} description={t("sprints.section.subtitle")} />
      <Tabs value={tab} onValueChange={(value) => setTab(value as SprintScope)}>
        <TabsList>
          <TabsTrigger value="project">{t("sprints.tab.project")}</TabsTrigger>
          <TabsTrigger value="global">{t("sprints.tab.global")}</TabsTrigger>
        </TabsList>
        <TabsContent value="project" className="mt-4">
          <SprintScopePanel scope="project" />
        </TabsContent>
        <TabsContent value="global" className="mt-4">
          <SprintScopePanel scope="global" />
        </TabsContent>
      </Tabs>
    </section>
  );
}
