import { useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useMoveProject } from "@/application/useCases/projects/useMoveProject";
import { useOpenProjectConfig } from "@/application/useCases/projects/useOpenProjectConfig";
import { useSaveGitSettings } from "@/application/useCases/projects/useSaveGitSettings";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import { type CheckRemedy, isAutomatic } from "@/domain/doctor/checkRemedy";
import { GitBranchPicker } from "@/presentation/components/common/GitBranchPicker";
import { Button } from "@/presentation/components/ui/button";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import type { HealthPlace } from "@/presentation/features/project-health/healthPlace";
import type { HealthRepairs } from "@/presentation/features/project-health/useHealthRepairs";

type RemedyActionProps = {
  remedy: CheckRemedy;
  place: HealthPlace | null;
  repairs: HealthRepairs;
  /** The person goes to another place of the app. */
  onLeave: () => void;
};

/** The button that solves a problem, or that leads to where a person does it. */
export function RemedyAction({ remedy, place, repairs, onLeave }: RemedyActionProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { activateProject } = useProjectCatalogMutations();
  const terminals = useBottomTerminals();
  const move = useMoveProject();
  const folder = usePickProjectDirectory();
  const config = useOpenProjectConfig();
  const button = (act: () => unknown, busy = false) => (
    <Button
      variant="outline"
      size="sm"
      className="shrink-0"
      disabled={busy}
      data-testid={`health-remedy-${remedy}`}
      onClick={() => void act()}
    >
      {t(`health.remedy.${remedy}`)}
    </Button>
  );
  const goTo = async (to: "/agents" | "/mcp") => {
    if (place) {
      await activateProject.mutateAsync(place.id);
    }
    onLeave();
    await navigate({ to });
  };
  if (isAutomatic(remedy)) {
    return button(() => repairs.run([remedy]));
  }
  if (remedy === "see_agents") {
    return button(() => goTo("/agents"));
  }
  if (!place) {
    return null;
  }
  switch (remedy) {
    case "open_mcp":
      return button(() => goTo("/mcp"));
    case "open_terminal":
      return button(async () => {
        await activateProject.mutateAsync(place.id);
        onLeave();
        terminals.open({ type: "project", projectId: place.id });
      });
    case "open_config":
      return config.supported ? button(() => config.open(place.path)) : null;
    case "choose_folder":
      return folder.supportsPicker
        ? button(async () => {
            const path = await folder.pickDirectory();
            if (path) {
              move.mutate({ projectId: place.id, path });
            }
          }, move.isPending)
        : null;
    case "choose_base_branch":
      return <BaseBranch place={place} />;
    default:
      return null;
  }
}

function BaseBranch({ place }: { place: HealthPlace }) {
  const save = useSaveGitSettings(place.id);
  return (
    <GitBranchPicker
      branchNames={place.branches}
      value={null}
      placeholderKey="health.remedy.choose_base_branch"
      className="w-36 shrink-0"
      disabled={save.isPending}
      onValueChange={(baseBranch) => (baseBranch ? save.mutate({ baseBranch }) : undefined)}
      data-testid="health-remedy-choose_base_branch"
    />
  );
}
