import { FolderOpen } from "lucide-react";
import { useTranslation } from "react-i18next";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { Button } from "@/presentation/components/ui/button";
import { ProjectField } from "@/presentation/features/projects/add/ProjectField";

type FolderFieldProps = {
  label: string;
  value: string;
  onChange: (value: string) => void;
  error?: string | null;
  disabled?: boolean;
  "data-testid"?: string;
};

/** A folder of this computer, typed or chosen in the window of the system. */
export function FolderField(props: FolderFieldProps) {
  const { t } = useTranslation();
  const { supportsPicker, pickDirectory } = usePickProjectDirectory();
  const choose = async () => {
    const picked = await pickDirectory();
    if (picked) {
      props.onChange(picked);
    }
  };
  return (
    <ProjectField {...props} placeholder={t("projects.add.folderPlaceholder")}>
      {supportsPicker ? (
        <Button
          variant="secondary"
          size="sm"
          className="h-7.5 text-xs"
          disabled={props.disabled}
          onClick={() => void choose()}
        >
          <FolderOpen aria-hidden />
          {t("projects.add.choose")}
        </Button>
      ) : null}
    </ProjectField>
  );
}
