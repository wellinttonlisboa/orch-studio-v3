import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { useRegisterProject } from "@/application/useCases/useRegisterProject";
import { useUiStore } from "@/stores/uiStore";

type Props = {
  open: boolean;
  onClose: () => void;
};

export function RegisterProjectDialog({ open, onClose }: Props) {
  const { t } = useTranslation();
  const register = useRegisterProject();
  const { supportsPicker, pickDirectory } = usePickProjectDirectory();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const [path, setPath] = useState("");
  const [displayName, setDisplayName] = useState("");

  if (!open) {
    return null;
  }

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();
    const trimmed = path.trim();
    if (!trimmed) {
      return;
    }
    const project = await register.mutateAsync({
      path: trimmed,
      displayName: displayName.trim() || undefined,
    });
    setActiveProjectId(project.id);
    setPath("");
    setDisplayName("");
    onClose();
  };

  const onBrowse = async () => {
    const picked = await pickDirectory();
    if (picked) {
      setPath(picked);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      <button
        type="button"
        className="absolute inset-0 bg-black/50"
        aria-label={t("action.cancel")}
        onClick={onClose}
      />
      <form
        className="board-surface relative z-10 w-full max-w-md space-y-4 p-5"
        role="dialog"
        aria-labelledby="register-project-title"
        onSubmit={onSubmit}
      >
        <h3 id="register-project-title" className="text-base font-semibold">
          {t("projects.register.title")}
        </h3>
        <div className="space-y-2">
          <label
            className="block text-xs text-[var(--color-text-secondary)]"
            htmlFor="project-path"
          >
            {t("projects.register.pathLabel")}
          </label>
          <div className="flex gap-2">
            <input
              id="project-path"
              className="min-w-0 flex-1 rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1.5 text-sm"
              value={path}
              onChange={(event) => setPath(event.target.value)}
              placeholder={t("projects.register.pathPlaceholder")}
              required
            />
            {supportsPicker ? (
              <button
                type="button"
                className="shrink-0 rounded border border-[var(--color-border-subtle)] px-3 py-1.5 text-xs"
                onClick={() => void onBrowse()}
              >
                {t("projects.register.browse")}
              </button>
            ) : null}
          </div>
        </div>
        <div className="space-y-2">
          <label
            className="block text-xs text-[var(--color-text-secondary)]"
            htmlFor="project-display-name"
          >
            {t("projects.register.displayNameLabel")}
          </label>
          <input
            id="project-display-name"
            className="w-full rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1.5 text-sm"
            value={displayName}
            onChange={(event) => setDisplayName(event.target.value)}
            placeholder={t("projects.register.displayNamePlaceholder")}
          />
        </div>
        <div className="flex justify-end gap-2">
          <button
            type="button"
            className="rounded border border-[var(--color-border-subtle)] px-3 py-1.5 text-xs"
            onClick={onClose}
          >
            {t("action.cancel")}
          </button>
          <button
            type="submit"
            className="rounded bg-[var(--color-accent)] px-3 py-1.5 text-xs font-medium text-white disabled:opacity-50"
            disabled={register.isPending}
          >
            {register.isPending ? t("state.loading") : t("projects.register.submit")}
          </button>
        </div>
      </form>
    </div>
  );
}
