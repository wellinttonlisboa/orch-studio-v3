import { Pencil } from "lucide-react";
import { useTranslation } from "react-i18next";
import { ProjectField } from "@/presentation/features/projects/add/ProjectField";

type NameFieldProps = {
  /** What the person wrote. Null while the name is the one of the folder. */
  written: string | null;
  /** Name of the folder. */
  usual: string;
  onChange: (value: string) => void;
  disabled?: boolean;
};

/** The name comes from the folder, and says that it can be another. */
export function NameField({ written, usual, onChange, disabled }: NameFieldProps) {
  const { t } = useTranslation();
  const value = written ?? usual;
  const changes = value !== "" && !disabled;
  return (
    <ProjectField
      label={t("projects.add.name")}
      hint={t(changes ? "projects.add.nameChanges" : "projects.add.optional")}
      value={value}
      onChange={onChange}
      placeholder={t("projects.add.namePlaceholder")}
      disabled={disabled}
      data-testid="add-project-name"
    >
      {changes ? (
        <Pencil className="mr-2 size-3.5 shrink-0 text-text-secondary" aria-hidden />
      ) : null}
    </ProjectField>
  );
}
