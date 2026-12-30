import { Trash2 } from "lucide-react";
import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAddAdditionalRoot } from "@/application/useCases/worktree/useAddAdditionalRoot";
import { useAdditionalRoots } from "@/application/useCases/worktree/useAdditionalRoots";
import { useRemoveAdditionalRoot } from "@/application/useCases/worktree/useRemoveAdditionalRoot";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";

type FoldersSettingsProps = { projectId: string; prepared: boolean };

/** Folders outside the project that its agents may use. */
export function FoldersSettings({ projectId, prepared }: FoldersSettingsProps) {
  const { t } = useTranslation();
  const folders = useAdditionalRoots(projectId).data ?? [];
  const add = useAddAdditionalRoot(projectId);
  const remove = useRemoveAdditionalRoot(projectId);
  const [label, setLabel] = useState("");
  const [path, setPath] = useState("");

  const save = (event: FormEvent) => {
    event.preventDefault();
    const place = path.trim();
    if (!place) {
      return;
    }
    add.mutate(
      {
        id: `root-${crypto.randomUUID()}`,
        label: label.trim() || place,
        path: place,
        readOnly: true,
        overlayMode: "read_only_mount",
      },
      {
        onSuccess: () => {
          setLabel("");
          setPath("");
        },
      },
    );
  };

  return (
    <SettingGroup
      title={t("settings.commands.ofProject")}
      place="team"
      data-testid="settings-additional-roots"
    >
      {folders.map((folder) => (
        <div
          key={folder.id}
          className="flex items-center gap-3 px-4 py-2.5"
          data-testid={`settings-additional-root-${folder.id}`}
        >
          <div className="min-w-0 flex-1">
            <p className="text-sm font-medium">{folder.label}</p>
            <code className="block truncate text-[13px] text-text-secondary">{folder.path}</code>
          </div>
          <Button
            type="button"
            size="icon-sm"
            variant="ghost"
            aria-label={t("settings.folders.removeOf", { name: folder.label })}
            disabled={!prepared || remove.isPending}
            onClick={() => remove.mutate(folder.id)}
          >
            <Trash2 aria-hidden />
          </Button>
        </div>
      ))}
      <form className="flex flex-wrap items-center gap-2 px-4 py-2.5" onSubmit={save}>
        <Input
          className="h-8 w-44"
          aria-label={t("settings.folders.label")}
          placeholder={t("settings.folders.label")}
          value={label}
          disabled={!prepared}
          onChange={(event) => setLabel(event.target.value)}
        />
        <Input
          className="h-8 min-w-56 flex-1 font-mono text-[13px] md:text-[13px]"
          aria-label={t("settings.folders.path")}
          placeholder={t("settings.folders.pathPlaceholder")}
          value={path}
          disabled={!prepared}
          onChange={(event) => setPath(event.target.value)}
        />
        <Button
          type="submit"
          size="sm"
          variant="outline"
          disabled={!prepared || add.isPending || path.trim() === ""}
          data-testid="settings-additional-root-add"
        >
          {t("settings.folders.add")}
        </Button>
      </form>
    </SettingGroup>
  );
}
