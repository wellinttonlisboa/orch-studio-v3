import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useListAgentProfiles } from "@/application/useCases/agentProfile/useListAgentProfiles";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import { useDeleteVaultSecret } from "@/application/useCases/vault/useDeleteVaultSecret";
import { useListVaultSecrets } from "@/application/useCases/vault/useListVaultSecrets";
import { useUpsertVaultSecret } from "@/application/useCases/vault/useUpsertVaultSecret";
import { useVaultStatus } from "@/application/useCases/vault/useVaultStatus";
import type { VaultSecretMetadata } from "@/domain/vault/vaultSecret";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import { Textarea } from "@/presentation/components/ui/textarea";
import { agentProfileName } from "@/presentation/lib/agentProfileTexts";

type EditorState = {
  key: string;
  label: string;
  description: string;
  allowedAgentProfileSlugs: string[];
  value: string;
  isNew: boolean;
};

const emptyEditor = (): EditorState => ({
  key: "",
  label: "",
  description: "",
  allowedAgentProfileSlugs: [],
  value: "",
  isNew: true,
});

export function VaultFeature() {
  const { t } = useTranslation();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("vault");
  const isGlobal = scope === "global";
  const listQuery = useListVaultSecrets(isGlobal ? "global" : "project", activeProjectId);
  const statusQuery = useVaultStatus();
  const profilesQuery = useListAgentProfiles();
  const upsertMutation = useUpsertVaultSecret();
  const deleteMutation = useDeleteVaultSecret();

  const [filter, setFilter] = useState("");
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [editor, setEditor] = useState<EditorState>(emptyEditor());
  const [deleteTarget, setDeleteTarget] = useState<VaultSecretMetadata | null>(null);

  const profileItems: EntityPickerItem[] = useMemo(
    () =>
      (profilesQuery.data ?? []).map((profile) => ({
        id: profile.slug,
        label: agentProfileName(profile, t),
        subtitle: profile.slug,
      })),
    [profilesQuery.data, t],
  );

  const filtered = useMemo(() => {
    const items = listQuery.data ?? [];
    const q = filter.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (row) =>
        row.key.toLowerCase().includes(q) ||
        row.label.toLowerCase().includes(q) ||
        row.reference.toLowerCase().includes(q),
    );
  }, [filter, listQuery.data]);

  const backendLabel = statusQuery.data
    ? t(`vault.backend.${statusQuery.data.backend}`)
    : t("vault.backend.unknown");

  const openRow = (row: VaultSecretMetadata) => {
    setSelectedKey(row.key);
    setEditor({
      key: row.key,
      label: row.label,
      description: row.description ?? "",
      allowedAgentProfileSlugs: [...row.allowedAgentProfileSlugs],
      value: "",
      isNew: false,
    });
  };

  const startNew = () => {
    setSelectedKey(null);
    setEditor(emptyEditor());
  };

  const save = () => {
    const scopeKind = isGlobal ? "global" : "project";
    const trimmedKey = editor.key.trim();
    const input = {
      scope: scopeKind as "global" | "project",
      projectId: isGlobal ? null : activeProjectId,
      key: trimmedKey,
      label: editor.label.trim(),
      description: editor.description.trim() ? editor.description.trim() : null,
      allowedAgentProfileSlugs: editor.allowedAgentProfileSlugs,
      ...(editor.isNew || editor.value.length > 0 ? { value: editor.value } : {}),
    };
    upsertMutation.mutate(input, {
      onSuccess: () => {
        toast.success(t("vault.toast.saved"));
        setSelectedKey(trimmedKey);
        setEditor((state) => ({ ...state, value: "", isNew: false }));
      },
    });
  };

  const copyReference = (reference: string) => {
    void navigator.clipboard.writeText(reference).then(
      () => toast.success(t("vault.toast.referenceCopied")),
      () => toast.error(t("vault.toast.error")),
    );
  };

  const confirmDelete = () => {
    if (!deleteTarget) return;
    const scopeKind = isGlobal ? "global" : "project";
    const deletedKey = deleteTarget.key;
    deleteMutation.mutate(
      {
        scope: scopeKind,
        projectId: isGlobal ? null : activeProjectId,
        key: deletedKey,
      },
      {
        onSuccess: () => {
          toast.success(t("vault.toast.deleted"));
          setDeleteTarget(null);
          if (selectedKey === deletedKey) {
            startNew();
          }
        },
      },
    );
  };

  const canSave =
    editor.key.trim().length > 0 &&
    editor.label.trim().length > 0 &&
    (editor.isNew ? editor.value.length > 0 : true) &&
    (isGlobal || Boolean(activeProjectId));

  return (
    <section className="mx-auto max-w-6xl space-y-6" data-testid="vault-feature">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PanelHeader
          title={t("vault.section.title")}
          description={t("vault.section.subtitle")}
          headingTestId="vault-feature-title"
        />
        <div className="flex flex-wrap items-center gap-2">
          <Badge variant="outline" data-testid="vault-backend-badge">
            {t("vault.backend.badge", { backend: backendLabel })}
          </Badge>
          <ScopeSwitcher
            scope={scope}
            onScopeChange={(next) => {
              setScope(next);
              startNew();
            }}
            projectLabel={projectLabel}
            data-testid="vault-scope-switcher"
          />
        </div>
      </div>

      {!isGlobal && !canUseProjectScope ? (
        <p className="text-sm text-text-secondary">{t("vault.projectRequired")}</p>
      ) : (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
          <div className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4">
            <div className="flex items-center gap-2">
              <Input
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
                placeholder={t("vault.search.placeholder")}
                aria-label={t("vault.search.label")}
              />
              <Button type="button" variant="outline" onClick={startNew} animatedIcon="plus">
                {t("vault.action.new")}
              </Button>
            </div>
            <ul className="space-y-1">
              {filtered.map((row) => (
                <li key={row.key}>
                  <button
                    type="button"
                    className={`flex w-full flex-col rounded-md border border-transparent px-3 py-2 text-left text-sm transition-colors hover:bg-surface-1 ${
                      selectedKey === row.key ? "border-border-hairline bg-surface-1" : ""
                    }`}
                    onClick={() => openRow(row)}
                  >
                    <span className="font-medium text-text-primary">{row.label}</span>
                    <span className="font-mono text-xs text-text-muted">{row.key}</span>
                  </button>
                </li>
              ))}
              {filtered.length === 0 ? (
                <li className="px-2 py-4 text-sm text-text-secondary">{t("vault.list.empty")}</li>
              ) : null}
            </ul>
          </div>

          <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
            <div className="space-y-1.5">
              <Label htmlFor="vault-key">{t("vault.field.key")}</Label>
              <Input
                id="vault-key"
                value={editor.key}
                onChange={(e) => setEditor((s) => ({ ...s, key: e.target.value }))}
                disabled={!editor.isNew}
                placeholder={t("vault.field.keyPlaceholder")}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="vault-label">{t("vault.field.label")}</Label>
              <Input
                id="vault-label"
                value={editor.label}
                onChange={(e) => setEditor((s) => ({ ...s, label: e.target.value }))}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="vault-description">{t("vault.field.description")}</Label>
              <Textarea
                id="vault-description"
                value={editor.description}
                onChange={(e) => setEditor((s) => ({ ...s, description: e.target.value }))}
                rows={3}
              />
            </div>
            <div className="space-y-1.5">
              <Label>{t("vault.field.allowedProfiles")}</Label>
              <EntityPicker
                mode="multiple"
                items={profileItems}
                value={editor.allowedAgentProfileSlugs}
                onValueChange={(ids) => setEditor((s) => ({ ...s, allowedAgentProfileSlugs: ids }))}
                placeholder={t("vault.picker.profiles")}
                searchPlaceholder={t("vault.picker.search")}
                emptyLabel={t("vault.picker.empty")}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="vault-value">{t("vault.field.value")}</Label>
              <Input
                id="vault-value"
                type="password"
                autoComplete="off"
                value={editor.value}
                onChange={(e) => setEditor((s) => ({ ...s, value: e.target.value }))}
                placeholder={
                  editor.isNew
                    ? t("vault.field.valuePlaceholderNew")
                    : t("vault.field.valuePlaceholderRotate")
                }
              />
              {!editor.isNew ? (
                <p className="text-xs text-text-secondary">{t("vault.field.valueHint")}</p>
              ) : null}
            </div>
            {selectedKey && listQuery.data?.find((r) => r.key === selectedKey)?.reference ? (
              <div className="flex flex-wrap items-center gap-2">
                <span className="text-xs text-text-secondary">{t("vault.field.reference")}</span>
                <Badge variant="secondary" className="font-mono text-xs font-normal">
                  {listQuery.data.find((r) => r.key === selectedKey)?.reference}
                </Badge>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => {
                    const reference = listQuery.data?.find((r) => r.key === selectedKey)?.reference;
                    if (reference) copyReference(reference);
                  }}
                >
                  {t("vault.action.copyReference")}
                </Button>
              </div>
            ) : null}
            <div className="flex flex-wrap gap-2">
              <Button
                type="button"
                onClick={save}
                disabled={!canSave || upsertMutation.isPending}
                animatedIcon="check"
              >
                {t("vault.action.save")}
              </Button>
              {selectedKey ? (
                <Button
                  type="button"
                  variant="destructive"
                  onClick={() => {
                    const row = listQuery.data?.find((r) => r.key === selectedKey);
                    if (row) setDeleteTarget(row);
                  }}
                  disabled={deleteMutation.isPending}
                >
                  {t("vault.action.delete")}
                </Button>
              ) : null}
            </div>
          </div>
        </div>
      )}

      <Dialog open={deleteTarget != null} onOpenChange={(open) => !open && setDeleteTarget(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("vault.delete.title")}</DialogTitle>
          </DialogHeader>
          <p className="text-sm text-text-secondary">
            {t("vault.delete.body", { key: deleteTarget?.key ?? "" })}
          </p>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => setDeleteTarget(null)}>
              {t("vault.delete.cancel")}
            </Button>
            <Button
              type="button"
              variant="destructive"
              onClick={confirmDelete}
              disabled={deleteMutation.isPending}
            >
              {t("vault.delete.confirm")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
