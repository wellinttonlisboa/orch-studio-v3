import { Plus } from "lucide-react";
import { useContext, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useActionsOfProject } from "@/application/useCases/projectAction/useActionsOfProject";
import {
  mainAction,
  newAction,
  type ProjectActionDraft,
} from "@/domain/projectAction/projectAction";
import { Button } from "@/presentation/components/ui/button";
import { ActionDialog } from "@/presentation/features/actions/ActionDialog";
import { HighlightedSetting } from "@/presentation/features/settings/highlightedSetting";
import { ProjectActionRow } from "@/presentation/features/settings/ProjectActionRow";

/** Commands of the project that run with one click. Each one says who has it. */
export function ProjectActionsGroup({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const actions = useActionsOfProject(projectId);
  const main = mainAction(actions);
  const [open, setOpen] = useState<{ action: ProjectActionDraft; isNew: boolean } | null>(null);
  const group = useRef<HTMLElement>(null);
  const wanted = useContext(HighlightedSetting) === "project.actions";
  const count = actions.length;
  useEffect(() => {
    // Again when they arrive: the list grows after the page is there.
    if (wanted && count >= 0) {
      group.current?.scrollIntoView({ block: "center" });
    }
  }, [count, wanted]);
  return (
    <section
      ref={group}
      className="space-y-2"
      aria-label={t("actions.title")}
      data-testid="setting-project.actions"
    >
      <header className="flex min-h-8 flex-wrap items-center gap-x-2.5 gap-y-1 px-0.5">
        <h3 className="text-sm font-semibold">{t("actions.title")}</h3>
        <span className="text-[13px] text-text-secondary">{t("actions.text")}</span>
        <Button
          size="sm"
          variant="outline"
          className="ml-auto"
          data-testid="settings-action-add"
          onClick={() =>
            setOpen({ action: newAction(`action-${crypto.randomUUID()}`, actions), isNew: true })
          }
        >
          <Plus aria-hidden />
          {t("actions.new")}
        </Button>
      </header>
      <div className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
        {actions.map((own) => (
          <ProjectActionRow
            key={own.id}
            projectId={projectId}
            action={own}
            main={own.id === main?.id}
            onEdit={() => setOpen({ action: own, isNew: false })}
          />
        ))}
        {actions.length === 0 ? (
          <p className="px-4 py-3 text-sm text-text-secondary">{t("actions.empty")}</p>
        ) : null}
      </div>
      {open ? <ActionDialog projectId={projectId} {...open} onClose={() => setOpen(null)} /> : null}
    </section>
  );
}
