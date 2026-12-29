import { useTranslation } from "react-i18next";
import { useRegisterProject } from "@/application/useCases/useRegisterProject";
import {
  AddProjectDialog,
  type AddProjectDialogProps,
} from "@/presentation/features/projects/add/AddProjectDialog";
import { AddProjectForm } from "@/presentation/features/projects/add/AddProjectForm";
import { factsOfFolder } from "@/presentation/features/projects/add/describeFolder";
import { FolderFacts } from "@/presentation/features/projects/add/FolderFacts";
import { FolderField } from "@/presentation/features/projects/add/FolderField";
import { NameField } from "@/presentation/features/projects/add/NameField";
import { useFolderToAdd } from "@/presentation/features/projects/add/useFolderToAdd";
import {
  projectStartDialogActionKey,
  projectStartDialogBusyKey,
  projectStartDialogTextKey,
  projectStartIcon,
  projectStartLabelKey,
} from "@/presentation/features/projects/start/projectStartWays";
import { useUiStore } from "@/stores/uiStore";

const WAY = "open" as const;

/** Registers a folder of this computer. Nothing in it changes. */
export function OpenFolderDialog({ open, onClose }: AddProjectDialogProps) {
  return (
    <AddProjectDialog open={open} onClose={onClose}>
      <OpenFolderForm onClose={onClose} />
    </AddProjectDialog>
  );
}

function OpenFolderForm({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const add = useRegisterProject();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const folder = useFolderToAdd(add.error);
  const facts = folder.analysis ? factsOfFolder(folder.analysis) : [];
  const submit = () =>
    add.mutate(folder.input, {
      onSuccess: (project) => {
        setActiveProjectId(project.id);
        onClose();
      },
    });
  return (
    <AddProjectForm
      icon={projectStartIcon(WAY)}
      title={t(projectStartLabelKey(WAY))}
      text={t(projectStartDialogTextKey(WAY))}
      action={t(projectStartDialogActionKey(WAY))}
      busyAction={t(projectStartDialogBusyKey(WAY))}
      busy={add.isPending}
      ready={folder.analysis !== null}
      onSubmit={submit}
      onClose={onClose}
    >
      <FolderField
        label={t("projects.add.folder")}
        value={folder.path}
        onChange={(path) => {
          add.reset();
          folder.setPath(path);
        }}
        error={folder.problem}
        disabled={add.isPending}
        data-testid="add-project-folder"
      />
      <FolderFacts facts={facts} />
      <NameField
        written={folder.written}
        usual={folder.usual}
        onChange={folder.setWritten}
        disabled={add.isPending}
      />
    </AddProjectForm>
  );
}
