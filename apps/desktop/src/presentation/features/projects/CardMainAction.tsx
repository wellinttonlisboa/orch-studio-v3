import { useTranslation } from "react-i18next";
import { useActionsOfProject } from "@/application/useCases/projectAction/useActionsOfProject";
import { mainAction } from "@/domain/projectAction/projectAction";
import { Button } from "@/presentation/components/ui/button";
import { ActionGlyph } from "@/presentation/features/actions/ActionGlyph";
import { TrustActionDialog } from "@/presentation/features/actions/TrustActionDialog";
import { useActionRunner } from "@/presentation/features/actions/useActionRunner";
import type { ProjectActions } from "@/presentation/features/projects/useProjectActions";

type CardMainActionProps = { projectId: string; actions: ProjectActions };

/** Runs the main action of a project from the list, and makes it the one in use. */
export function CardMainAction({ projectId, actions }: CardMainActionProps) {
  const { t } = useTranslation();
  const main = mainAction(useActionsOfProject(projectId));
  const { run, busy, asking } = useActionRunner(projectId);
  if (!main) {
    return null;
  }
  return (
    <>
      <Button
        size="sm"
        variant="ghost"
        className="-ml-2 mr-auto min-w-0 px-2 text-xs"
        disabled={actions.busy || busy}
        title={main.command}
        aria-label={t("actions.run", { name: main.name })}
        data-testid="hub-project-action"
        onClick={async () => {
          await actions.activate(projectId);
          run(main, { type: "project", projectId });
        }}
      >
        <ActionGlyph icon={main.icon} className="text-status-emerald" />
        <span className="truncate">{main.name}</span>
      </Button>
      <TrustActionDialog {...asking} />
    </>
  );
}
