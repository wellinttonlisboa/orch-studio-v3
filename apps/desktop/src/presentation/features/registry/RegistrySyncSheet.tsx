import { Building2, GitBranch, Layers, Pin, ShieldAlert, ShieldCheck, User } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ItemKind } from "@/domain/registry/itemKind";
import { ITEM_KINDS } from "@/domain/registry/itemKind";
import type { RegistryLayer } from "@/domain/registry/registryLayer";
import type { SyncChange, SyncPreview } from "@/domain/registry/syncPreview";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/presentation/components/ui/sheet";
import { lockfileDiff } from "@/presentation/features/registry/lockfileDiff";
import { REGISTRY_KIND_ICON } from "@/presentation/features/registry/registryKindIcon";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

const LAYER_ICON: Record<RegistryLayer, typeof Building2> = {
  organization: Building2,
  user: User,
  workspace: Layers,
};

type RegistrySyncSheetProps = {
  open: boolean;
  preview: SyncPreview | null;
  trusted: boolean;
  applying: boolean;
  onOpenChange: (open: boolean) => void;
  onKeepPinned: () => void;
  onApprove: () => void;
  onApply: () => void;
};

function changesOf(preview: SyncPreview, kind: ItemKind): SyncChange[] {
  return preview.changes.filter((change) => change.kind === kind);
}

/** Review sheet for a registry sync. */
export function RegistrySyncSheet({
  open,
  preview,
  trusted,
  applying,
  onOpenChange,
  onKeepPinned,
  onApprove,
  onApply,
}: RegistrySyncSheetProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const pending = (preview?.executableChanges.length ?? 0) > 0 && !trusted;
  const upToDate = preview?.upToDateLayers.map((layer) => t(`registry.layer.${layer}`)).join(", ");

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent
        side="right"
        className="top-2 right-2 bottom-2 left-16 h-[calc(100vh-1rem)] w-[calc(100vw-4.5rem)] max-w-none rounded-xl border p-0"
        data-testid="registry-sync-sheet"
      >
        <div className="flex h-full flex-col">
          <SheetHeader className="border-b border-border-hairline px-5 py-4 pr-16">
            <div className="flex items-center gap-2">
              <SheetTitle>{t("registry.sync.title")}</SheetTitle>
              {pending ? <Badge variant="warning">{t("registry.sync.needsYou")}</Badge> : null}
              <span className="ml-auto text-xs text-text-muted">{t("registry.sync.esc")}</span>
            </div>
            <SheetDescription>
              {preview
                ? t("registry.sync.fetched", {
                    ago: formats.shortAgo(preview.fetchedAtUnixMs),
                    updates: preview.registriesWithUpdates,
                    layers: upToDate || t("registry.sync.noneUpToDate"),
                  })
                : t("registry.sync.loading")}
            </SheetDescription>
          </SheetHeader>
          <div className="min-h-0 flex-1 space-y-4 overflow-y-auto px-5 py-4">
            {preview && preview.executableChanges.length > 0 ? (
              <Notice
                tone="you"
                icon={ShieldAlert}
                title={t("registry.sync.executables", { count: preview.executableChanges.length })}
                actions={
                  <div className="flex gap-2">
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      data-testid="registry-keep-pinned"
                      onClick={onKeepPinned}
                    >
                      <Pin className="size-3.5" aria-hidden />
                      {t("registry.sync.keepPinned")}
                    </Button>
                    <Button
                      type="button"
                      size="sm"
                      data-testid="registry-approve-trust"
                      onClick={onApprove}
                    >
                      <ShieldCheck className="size-3.5" aria-hidden />
                      {t("registry.sync.approveTrust")}
                    </Button>
                  </div>
                }
              >
                <p className="text-xs text-text-secondary">{t("registry.sync.neverRun")}</p>
                <div className="mt-2 grid gap-2 md:grid-cols-2">
                  {preview.executableChanges.map((change) => (
                    <div
                      key={change.hash}
                      className="rounded-lg border border-border-hairline bg-surface-elevated p-3"
                    >
                      <div className="mb-2 flex items-center justify-between gap-2 text-xs">
                        <span className="font-medium">{change.slug}</span>
                        <span className="text-text-muted">
                          {t(`registry.layer.${change.layer}`)} ·{" "}
                          {change.isNew
                            ? t("registry.sync.executableNew")
                            : t("registry.sync.executableChanged")}
                        </span>
                      </div>
                      {change.before ? (
                        <p className="font-mono text-xs text-destructive">- {change.before}</p>
                      ) : null}
                      <p className="font-mono text-xs text-status-emerald">+ {change.after}</p>
                    </div>
                  ))}
                </div>
              </Notice>
            ) : null}
            {preview ? (
              <div className="grid gap-4 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,0.8fr)]">
                <div className="space-y-4">
                  <section className="rounded-xl border border-border-hairline p-3">
                    <h3 className="mb-2 text-sm font-semibold">
                      {t("registry.sync.incoming", { count: preview.incomingCommits.length })}
                    </h3>
                    <ul className="space-y-2">
                      {preview.incomingCommits.map((commit) => {
                        const Icon = LAYER_ICON[commit.layer];
                        return (
                          <li key={commit.sha} className="flex items-start gap-2 text-xs">
                            <span className="font-mono text-primary">{commit.shaShort}</span>
                            <Badge variant="outline" className="gap-1">
                              <Icon className="size-3" aria-hidden />
                              {t(`registry.layer.${commit.layer}`)}
                            </Badge>
                            <span className="min-w-0 flex-1">{commit.summary}</span>
                            <span className="text-text-muted">
                              {commit.author} · {formats.shortAgo(commit.committedAtUnixMs)}
                            </span>
                          </li>
                        );
                      })}
                    </ul>
                  </section>
                  <section className="rounded-xl border border-border-hairline p-3">
                    <div className="mb-2 flex items-center justify-between">
                      <h3 className="text-sm font-semibold">
                        {t("registry.sync.changes", { count: preview.changes.length })}
                      </h3>
                      {preview.changes.some((change) => change.localOverridePreserved) ? (
                        <span className="text-xs text-text-muted">
                          {t("registry.sync.overridePreserved")}
                        </span>
                      ) : null}
                    </div>
                    <div className="space-y-3">
                      {ITEM_KINDS.map((kind) => {
                        const rows = changesOf(preview, kind);
                        if (rows.length === 0) return null;
                        const Icon = REGISTRY_KIND_ICON[kind];
                        return (
                          <div key={kind}>
                            <p className="mb-1 flex items-center gap-1 text-xs font-medium text-text-secondary">
                              <Icon className="size-3.5" aria-hidden />
                              {t(`registry.tab.${kind}`)}
                            </p>
                            <ul className="space-y-1">
                              {rows.map((change) => (
                                <li
                                  key={`${change.kind}-${change.slug}`}
                                  className="flex items-center gap-2 text-xs"
                                >
                                  <Badge
                                    variant={
                                      change.change === "added"
                                        ? "success"
                                        : change.change === "removed"
                                          ? "destructive"
                                          : "warning"
                                    }
                                  >
                                    {change.change === "added"
                                      ? t("registry.sync.mark.added")
                                      : change.change === "removed"
                                        ? t("registry.sync.mark.removed")
                                        : t("registry.sync.mark.changed")}
                                  </Badge>
                                  <span className="min-w-0 flex-1 font-medium">{change.slug}</span>
                                  <span className="text-text-muted">
                                    {t(`registry.layer.${change.origin}`)}
                                  </span>
                                  <span>
                                    {change.change === "added"
                                      ? t("registry.sync.newVersion", {
                                          version: change.toVersion ?? "",
                                        })
                                      : change.change === "removed"
                                        ? t("registry.sync.removedVersion", {
                                            version: change.fromVersion ?? "",
                                          })
                                        : t("registry.sync.changedVersion", {
                                            from: change.fromVersion ?? "",
                                            to: change.toVersion ?? "",
                                          })}
                                  </span>
                                </li>
                              ))}
                            </ul>
                          </div>
                        );
                      })}
                    </div>
                  </section>
                </div>
                <section className="rounded-xl border border-border-hairline p-3">
                  <div className="mb-2 flex items-center justify-between">
                    <h3 className="text-sm font-semibold">{t("registry.sync.lockfile")}</h3>
                    <span className="font-mono text-xs text-text-muted">.code/registry.lock</span>
                  </div>
                  <ol className="space-y-0.5 font-mono text-[11px]">
                    {lockfileDiff(preview.lockfileCurrent, preview.lockfileProposed).map((line) => (
                      <li
                        key={line.key}
                        className={cn(
                          "flex gap-2 rounded px-1",
                          line.tone === "removed" && "bg-destructive/10 text-destructive",
                          line.tone === "added" && "bg-status-emerald/10 text-status-emerald",
                        )}
                      >
                        <span className="w-4 shrink-0 text-right text-text-muted">
                          {line.number ?? ""}
                        </span>
                        <span>
                          {line.tone === "removed" ? "- " : line.tone === "added" ? "+ " : ""}
                          {line.text}
                        </span>
                      </li>
                    ))}
                  </ol>
                  {preview.upToDateLayers.map((layer) => (
                    <p key={layer} className="mt-2 text-xs text-text-muted">
                      {t("registry.sync.layerStays", { layer: t(`registry.layer.${layer}`) })}
                    </p>
                  ))}
                  <p className="mt-3 flex items-center gap-1 text-xs text-text-muted">
                    <GitBranch className="size-3.5" aria-hidden />
                    {t("registry.sync.afterApplying")}
                  </p>
                </section>
              </div>
            ) : null}
          </div>
          <footer className="flex items-center justify-between gap-3 border-t border-border-hairline px-5 py-3">
            <p className="flex items-center gap-1 text-xs text-text-muted">
              <Pin className="size-3.5" aria-hidden />
              {t("registry.sync.keepPinnedHint")}
            </p>
            <div className="flex gap-2">
              <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
                {t("registry.sync.close")}
              </Button>
              <Button
                type="button"
                data-testid="registry-apply-sync"
                disabled={applying || pending || !preview}
                onClick={onApply}
              >
                {t("registry.sync.apply")}
              </Button>
            </div>
          </footer>
        </div>
      </SheetContent>
    </Sheet>
  );
}
