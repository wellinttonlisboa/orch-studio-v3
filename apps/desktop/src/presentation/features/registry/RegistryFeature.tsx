import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { HardDrive, Layers, Lock, Plus, RefreshCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { EffectiveItem } from "@/domain/registry/effectiveItem";
import type { RegistryLayer } from "@/domain/registry/registryLayer";
import type { SyncPreview } from "@/domain/registry/syncPreview";
import { ProjectPicker } from "@/presentation/components/ProjectPicker";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Empty, EmptyHeader } from "@/presentation/components/ui/empty";
import { Textarea } from "@/presentation/components/ui/textarea";
import { AddRegistryDialog } from "@/presentation/features/registry/AddRegistryDialog";
import { EffectiveConfiguration } from "@/presentation/features/registry/EffectiveConfiguration";
import { RegistryCard } from "@/presentation/features/registry/RegistryCard";
import { RegistrySyncSheet } from "@/presentation/features/registry/RegistrySyncSheet";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Registry page: layered git registries and the effective configuration. */
export function RegistryFeature() {
  const { t } = useTranslation();
  const formats = useFormats();
  const { registry } = useGateways();
  const { activeProjectId, activeProject, setActiveProjectId } = useActiveProject();
  const queryClient = useQueryClient();
  const [addOpen, setAddOpen] = useState(false);
  const [syncOpen, setSyncOpen] = useState(false);
  const [preview, setPreview] = useState<SyncPreview | null>(null);
  const [trusted, setTrusted] = useState(false);
  const [lockOpen, setLockOpen] = useState(false);
  const [overrideItem, setOverrideItem] = useState<EffectiveItem | null>(null);
  const [overrideBody, setOverrideBody] = useState("");

  const overviewQuery = useQuery({
    queryKey: ["registry", activeProjectId, registry.kind],
    queryFn: () => registry.overview(activeProjectId ?? ""),
    enabled: Boolean(activeProjectId),
  });

  const invalidate = () => {
    void queryClient.invalidateQueries({ queryKey: ["registry"] });
  };

  const addMutation = useMutation({
    mutationFn: (input: { url: string; gitRef: string; layer: RegistryLayer; name: string }) =>
      registry.addRegistry({ ...input, projectId: activeProjectId ?? undefined }),
    meta: { announceFailure: true },
    onSuccess: () => {
      setAddOpen(false);
      invalidate();
    },
  });

  const removeMutation = useMutation({
    mutationFn: (id: string) => registry.removeRegistry(id),
    meta: { announceFailure: true },
    onSuccess: invalidate,
  });

  const previewMutation = useMutation({
    mutationFn: () => registry.previewSync(activeProjectId ?? ""),
    meta: { announceFailure: true },
    onSuccess: (next) => {
      setPreview(next);
      setTrusted(next.executableChanges.length === 0);
      setSyncOpen(true);
    },
  });

  const applyMutation = useMutation({
    mutationFn: (input: { keepPinned: boolean; approveExecutables: boolean }) =>
      registry.applySync(activeProjectId ?? "", input),
    meta: { announceFailure: true },
    onSuccess: () => {
      setSyncOpen(false);
      setPreview(null);
      invalidate();
    },
  });

  const pinMutation = useMutation({
    mutationFn: (item: EffectiveItem) =>
      registry.pinItem(activeProjectId ?? "", item.kind, item.slug),
    meta: { announceFailure: true },
    onSuccess: invalidate,
  });

  const overrideMutation = useMutation({
    mutationFn: (item: EffectiveItem) =>
      registry.overrideItem(activeProjectId ?? "", item.kind, item.slug, overrideBody),
    meta: { announceFailure: true },
    onSuccess: () => {
      setOverrideItem(null);
      invalidate();
    },
  });

  const trustMutation = useMutation({
    mutationFn: () =>
      registry.trustExecutables(
        activeProjectId ?? "",
        preview?.executableChanges.map((change) => change.hash) ?? [],
      ),
    meta: { announceFailure: true },
    onSuccess: () => setTrusted(true),
  });

  const overview = overviewQuery.data;
  const projectLabel = activeProject?.displayName ?? activeProjectId ?? "";
  const updatesAvailable =
    overview?.registries.filter((item) => item.status === "updates_available").length ?? 0;

  if (!activeProjectId) {
    return (
      <Empty data-testid="registry-no-project">
        <EmptyHeader>{t("registry.noProject")}</EmptyHeader>
      </Empty>
    );
  }

  return (
    <section className="space-y-3" data-testid="registry-page">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight" data-testid="registry-title">
            {t("registry.title")}
          </h1>
          <p className="text-sm text-text-muted">{t("registry.subtitle")}</p>
        </div>
        <div className="flex items-center gap-2">
          {activeProject ? (
            <div className="flex items-center gap-1.5 rounded-md border border-border-hairline px-2 py-1">
              <span className="text-xs text-text-muted">{t("registry.project")}</span>
              <ProjectPicker active={activeProject} onPick={setActiveProjectId} />
            </div>
          ) : null}
          <Button
            type="button"
            variant="outline"
            data-testid="registry-add"
            onClick={() => setAddOpen(true)}
          >
            <Plus className="size-4" aria-hidden />
            {t("registry.add.open")}
          </Button>
          <Button
            type="button"
            data-testid="registry-sync"
            disabled={previewMutation.isPending}
            onClick={() => previewMutation.mutate()}
          >
            <RefreshCw className="size-4" aria-hidden />
            {t("registry.sync.open")}
            {updatesAvailable > 0 ? (
              <Badge
                variant="secondary"
                className="bg-primary-foreground/20 text-primary-foreground"
              >
                {updatesAvailable}
              </Badge>
            ) : null}
          </Button>
        </div>
      </div>

      {overviewQuery.error ? (
        <p className="text-sm text-destructive">
          <RequestErrorText error={overviewQuery.error} />
        </p>
      ) : null}

      {overview ? (
        <>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className="flex items-center gap-2 text-sm">
              <span className="font-semibold">{t("registry.list.heading")}</span>
              <Badge variant="secondary" className="rounded-full px-2">
                {overview.registries.length}
              </Badge>
              <span className="text-text-muted">{t("registry.list.layers")}</span>
            </p>
            <p className="flex items-center gap-1 text-xs text-text-muted">
              <HardDrive className="size-3.5" aria-hidden />
              {t("registry.cache", {
                count: overview.cacheRegistries,
                size: formats.size(overview.cacheBytes),
              })}
            </p>
          </div>
          <div className="grid gap-2 lg:grid-cols-3">
            {overview.registries.map((item) => (
              <RegistryCard
                key={item.id}
                registry={item}
                onRemove={(id) => removeMutation.mutate(id)}
              />
            ))}
          </div>
          <EffectiveConfiguration
            overview={overview}
            projectLabel={projectLabel}
            onPin={(item) => pinMutation.mutate(item)}
            onOverride={(item) => {
              setOverrideItem(item);
              setOverrideBody("");
            }}
          />
          <footer className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-border-hairline px-4 py-3 text-xs">
            <p className="flex items-center gap-2">
              <Layers className="size-3.5 text-primary" aria-hidden />
              {t("registry.materialized", { project: projectLabel })}{" "}
              <span className="rounded-md bg-surface-docked px-1.5 py-0.5 font-mono">.claude/</span>{" "}
              ·{" "}
              <span className="rounded-md bg-surface-docked px-1.5 py-0.5 font-mono">
                .cursor/rules/*.mdc
              </span>{" "}
              ·{" "}
              <span className="rounded-md bg-surface-docked px-1.5 py-0.5 font-mono">
                AGENTS.md
              </span>
            </p>
            <p className="flex items-center gap-2">
              <Lock className="size-3.5" aria-hidden />
              <span className="rounded-md bg-surface-docked px-1.5 py-0.5 font-mono">
                .code/registry.lock
              </span>
              <Button
                type="button"
                variant="link"
                size="xs"
                data-testid="registry-view-lockfile"
                onClick={() => setLockOpen(true)}
              >
                {t("registry.viewLockfile")}
              </Button>
            </p>
          </footer>
        </>
      ) : null}

      <AddRegistryDialog
        open={addOpen}
        onOpenChange={setAddOpen}
        pending={addMutation.isPending}
        onAdd={(input) => addMutation.mutate(input)}
      />
      <RegistrySyncSheet
        open={syncOpen}
        preview={preview}
        trusted={trusted}
        applying={applyMutation.isPending}
        onOpenChange={setSyncOpen}
        onKeepPinned={() => applyMutation.mutate({ keepPinned: true, approveExecutables: false })}
        onApprove={() => trustMutation.mutate()}
        onApply={() =>
          applyMutation.mutate({
            keepPinned: false,
            approveExecutables: trusted && (preview?.executableChanges.length ?? 0) > 0,
          })
        }
      />
      <Dialog open={lockOpen} onOpenChange={setLockOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("registry.lockfileTitle")}</DialogTitle>
          </DialogHeader>
          <pre className="max-h-80 overflow-auto rounded-md bg-surface-docked p-3 font-mono text-xs">
            {overview?.lockfile}
          </pre>
        </DialogContent>
      </Dialog>
      <Dialog open={overrideItem !== null} onOpenChange={(open) => !open && setOverrideItem(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {overrideItem?.localOverride
                ? t("registry.action.editOverride")
                : t("registry.action.override")}
            </DialogTitle>
          </DialogHeader>
          <Textarea
            data-testid="registry-override-body"
            value={overrideBody}
            onChange={(event) => setOverrideBody(event.target.value)}
          />
          <DialogFooter>
            <Button
              type="button"
              data-testid="registry-override-save"
              disabled={!overrideItem || overrideMutation.isPending}
              onClick={() => overrideItem && overrideMutation.mutate(overrideItem)}
            >
              {t("registry.override.save")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
