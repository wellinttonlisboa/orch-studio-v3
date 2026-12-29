import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { useNewProjectDefaults } from "@/application/useCases/settings/useNewProjectDefaults";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import { folderInside, repositoryName } from "@/domain/project/folderName";
import {
  AddProjectDialog,
  type AddProjectDialogProps,
} from "@/presentation/features/projects/add/AddProjectDialog";
import { AddProjectForm } from "@/presentation/features/projects/add/AddProjectForm";
import { type FolderFact, FolderFacts } from "@/presentation/features/projects/add/FolderFacts";
import { FolderField } from "@/presentation/features/projects/add/FolderField";
import { NameField } from "@/presentation/features/projects/add/NameField";
import { ProjectField } from "@/presentation/features/projects/add/ProjectField";
import {
  projectStartDialogActionKey,
  projectStartDialogBusyKey,
  projectStartDialogTextKey,
  projectStartIcon,
  projectStartLabelKey,
} from "@/presentation/features/projects/start/projectStartWays";
import { useErrorText } from "@/presentation/hooks/useErrorText";

const WAY = "clone" as const;

/** What another folder solves. Everything else is about the repository. */
const OF_THE_FOLDER = ["project.folder_taken", "project.id_taken", "file.unsafe_path"];

/** Brings a repository from GitHub to a folder of its own, and opens it. */
export function CloneRepositoryDialog({ open, onClose }: AddProjectDialogProps) {
  return (
    <AddProjectDialog open={open} onClose={onClose}>
      <CloneRepositoryForm onClose={onClose} />
    </AddProjectDialog>
  );
}

function CloneRepositoryForm({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const { cloneGitHubProject: clone } = useProjectCatalogMutations();
  const defaults = useNewProjectDefaults().data;
  const [repository, setRepository] = useState("");
  const [parent, setParent] = useState("");
  const [written, setWritten] = useState<string | null>(null);
  const seen = useRef(true);
  useEffect(() => {
    seen.current = true;
    return () => {
      seen.current = false;
    };
  }, []);

  const name = repositoryName(repository);
  const code = clone.error instanceof HttpRequestError ? clone.error.body?.code : undefined;
  const problem = clone.error ? errorText(clone.error) : null;
  const isOfFolder = code !== undefined && OF_THE_FOLDER.includes(code);
  const facts: FolderFact[] = [];
  if (clone.isPending) {
    facts.push({ mark: "works", text: "projects.add.fact.downloading" });
  } else if (name && parent.trim() && !problem) {
    facts.push({
      mark: "place",
      text: "projects.add.fact.goesTo",
      name: folderInside(parent, name),
    });
    if (defaults?.prepareAfterClone) {
      facts.push({ mark: "adds", text: "projects.add.fact.preparesAfter" });
    }
  }

  const submit = async () => {
    const displayName = written?.trim() || undefined;
    try {
      await clone.mutateAsync({
        repo: repository.trim(),
        parentDir: parent.trim(),
        displayName,
      });
      if (seen.current) {
        onClose();
      }
    } catch (error) {
      // It went on after the window closed, so there is no field to tell it.
      if (!seen.current) {
        toast.error(errorText(error));
      }
    }
  };

  return (
    <AddProjectForm
      icon={projectStartIcon(WAY)}
      title={t(projectStartLabelKey(WAY))}
      text={t(projectStartDialogTextKey(WAY))}
      action={t(projectStartDialogActionKey(WAY))}
      busyAction={t(projectStartDialogBusyKey(WAY))}
      busy={clone.isPending}
      ready={repository.trim() !== "" && parent.trim() !== ""}
      onSubmit={() => void submit()}
      onClose={onClose}
    >
      <ProjectField
        label={t("projects.add.repository")}
        value={repository}
        onChange={(value) => {
          clone.reset();
          setRepository(value);
        }}
        placeholder={t("projects.add.repositoryPlaceholder")}
        error={isOfFolder ? null : problem}
        disabled={clone.isPending}
        data-testid="add-project-repository"
      />
      <FolderField
        label={t("projects.add.keepIn")}
        value={parent}
        onChange={(value) => {
          clone.reset();
          setParent(value);
        }}
        error={isOfFolder ? problem : null}
        disabled={clone.isPending}
        data-testid="add-project-folder"
      />
      <FolderFacts facts={facts} />
      <NameField
        written={written}
        usual={name ?? ""}
        onChange={setWritten}
        disabled={clone.isPending}
      />
    </AddProjectForm>
  );
}
