import { Lock, Pin, Shield, TriangleAlert, XIcon } from "lucide-react";
import { Dialog as SheetPrimitive } from "radix-ui";
import { useTranslation } from "react-i18next";
import type { ItemKind } from "@/domain/registry/itemKind";
import { ITEM_KINDS } from "@/domain/registry/itemKind";
import type { SyncChange, SyncPreview } from "@/domain/registry/syncPreview";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Kbd } from "@/presentation/components/ui/kbd";
import {
  Sheet,
  SheetClose,
  SheetDescription,
  SheetOverlay,
  SheetPortal,
  SheetTitle,
} from "@/presentation/components/ui/sheet";
import { lockCommitSha } from "@/presentation/features/registry/lockCommitSha";
import { lockfileDiff } from "@/presentation/features/registry/lockfileDiff";
import { REGISTRY_KIND_ICON } from "@/presentation/features/registry/registryKindIcon";
import { RegistryOriginBadge } from "@/presentation/features/registry/registryOriginBadge";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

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

const MARK_CLASS: Record<SyncChange["change"], string> = {
  changed: "bg-status-amber/15 text-status-amber",
  added: "bg-status-emerald/15 text-status-emerald",
  removed: "bg-destructive/15 text-destructive",
};

const AFTER_PATHS = [".claude/", ".cursor/rules/*.mdc", "AGENTS.md"] as const;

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
  const preserved = preview?.changes.filter((change) => change.localOverridePreserved).length ?? 0;

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetPortal>
        <SheetOverlay className="top-titlebar" />
        <SheetPrimitive.Content
          data-slot="sheet-content"
          data-testid="registry-sync-sheet"
          className={cn(
            "fixed top-titlebar right-0 bottom-0 left-[95px] z-50 flex flex-col border-l border-border-hairline bg-surface-elevated shadow-lg",
            "transition ease-in-out data-[state=closed]:animate-out data-[state=closed]:duration-300 data-[state=open]:animate-in data-[state=open]:duration-500",
            "data-[state=closed]:slide-out-to-right data-[state=open]:slide-in-from-right",
          )}
        >
          <div className="flex h-full flex-col">
            <header className="border-b border-border-hairline px-5 py-3 pr-20">
              <div className="flex items-center gap-2">
                <SheetTitle>{t("registry.sync.title")}</SheetTitle>
                {pending ? (
                  <Badge variant="warning" className="gap-1 rounded-full">
                    <Shield className="size-3" aria-hidden />
                    {t("registry.sync.needsYou")}
                  </Badge>
                ) : null}
                <Kbd className="ml-auto rounded-md border border-border-hairline bg-surface-docked px-1.5 py-0.5">
                  {t("registry.sync.esc")}
                </Kbd>
              </div>
              <SheetDescription className="mt-1">
                {preview
                  ? t("registry.sync.fetched", {
                      ago: formats.shortAgo(preview.fetchedAtUnixMs),
                      updates: preview.registriesWithUpdates,
                      layers: upToDate || t("registry.sync.noneUpToDate"),
                    })
                  : t("registry.sync.loading")}
              </SheetDescription>
              <SheetClose className="absolute top-4 right-4 grid size-7 place-items-center rounded-md text-text-muted">
                <XIcon className="size-4" />
                <span className="sr-only">{t("ui.sheet.close")}</span>
              </SheetClose>
            </header>
            <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-hidden px-5 py-3">
              {preview && preview.executableChanges.length > 0 ? (
                <section className="rounded-xl border border-amber-200 bg-amber-50 p-3">
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex min-w-0 items-start gap-2">
                      <TriangleAlert
                        className="mt-0.5 size-4 shrink-0 text-status-amber"
                        aria-hidden
                      />
                      <div>
                        <p className="text-sm font-semibold text-text-primary">
                          {t("registry.sync.executables", {
                            count: preview.executableChanges.length,
                          })}
                        </p>
                        <p className="text-xs text-text-secondary">{t("registry.sync.neverRun")}</p>
                      </div>
                    </div>
                    <div className="flex shrink-0 gap-2">
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        data-testid="registry-keep-pinned"
                        onClick={onKeepPinned}
                      >
                        <Lock className="size-3.5" aria-hidden />
                        {t("registry.sync.keepPinned")}
                      </Button>
                      <Button
                        type="button"
                        size="sm"
                        data-testid="registry-approve-trust"
                        onClick={onApprove}
                      >
                        <Shield className="size-3.5" aria-hidden />
                        {t("registry.sync.approveTrust")}
                      </Button>
                    </div>
                  </div>
                  <div className="mt-2 grid gap-2 md:grid-cols-2">
                    {preview.executableChanges.map((change) => (
                      <div
                        key={change.hash}
                        className="overflow-hidden rounded-lg border border-amber-200 bg-surface-elevated"
                      >
                        <div className="flex items-center justify-between gap-2 px-3 py-2 text-xs">
                          <span className="font-mono font-medium">{change.slug}</span>
                          <span className="text-text-muted">
                            {change.isNew
                              ? t(`registry.layer.${change.layer}`)
                              : `${t(`registry.layer.${change.layer}`)} · ${t("registry.sync.executableChanged")}`}
                          </span>
                        </div>
                        {change.before ? (
                          <p className="bg-destructive/10 px-3 py-1 font-mono text-xs text-destructive">
                            - {change.before}
                          </p>
                        ) : null}
                        <p className="bg-status-emerald/10 px-3 py-1 font-mono text-xs text-status-emerald">
                          + {change.after}
                        </p>
                        {change.isNew ? (
                          <p className="px-3 py-1 text-xs text-text-muted">
                            {t("registry.sync.executableNew")}
                          </p>
                        ) : null}
                      </div>
                    ))}
                  </div>
                </section>
              ) : null}
              {preview ? (
                <div className="grid min-h-0 flex-1 items-stretch gap-3 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,0.85fr)]">
                  <div className="min-h-0 space-y-2 overflow-y-auto">
                    <section className="rounded-xl border border-border-hairline">
                      <h3 className="flex items-center gap-2 px-3 py-2 text-sm font-semibold">
                        {t("registry.sync.incomingTitle")}
                        <Badge variant="secondary" className="rounded-full px-2">
                          {preview.incomingCommits.length}
                        </Badge>
                      </h3>
                      <ul>
                        {preview.incomingCommits.map((commit) => (
                          <li
                            key={commit.sha}
                            className="flex items-center gap-2 border-t border-border-hairline px-3 py-1.5 text-xs"
                          >
                            <span className="font-mono text-primary">{commit.shaShort}</span>
                            <RegistryOriginBadge origin={commit.layer} />
                            <span className="min-w-0 flex-1 truncate">{commit.summary}</span>
                            <span className="shrink-0 text-text-muted">
                              {commit.author} · {formats.shortAgo(commit.committedAtUnixMs)}
                            </span>
                          </li>
                        ))}
                      </ul>
                    </section>
                    <section className="overflow-hidden rounded-xl border border-border-hairline">
                      <div className="flex items-center justify-between gap-2 px-3 py-2">
                        <h3 className="flex items-center gap-2 text-sm font-semibold">
                          {t("registry.sync.changesTitle")}
                          <Badge variant="secondary" className="rounded-full px-2">
                            {preview.changes.length}
                          </Badge>
                        </h3>
                        {preserved > 0 ? (
                          <span className="text-xs text-text-muted">
                            {t("registry.sync.overridesPreserved", { count: preserved })}
                          </span>
                        ) : null}
                      </div>
                      <table className="w-full text-xs">
                        <tbody>
                          {ITEM_KINDS.map((kind) => {
                            const rows = changesOf(preview, kind);
                            if (rows.length === 0) return null;
                            const Icon = REGISTRY_KIND_ICON[kind];
                            return rows.map((change, index) => (
                              <tr
                                key={`${change.kind}-${change.slug}`}
                                className="border-t border-border-hairline"
                              >
                                {index === 0 ? (
                                  <td
                                    rowSpan={rows.length}
                                    className="w-28 px-3 py-1.5 align-top text-text-secondary"
                                  >
                                    <span className="flex items-center gap-1.5 font-medium">
                                      <Icon className="size-3.5" aria-hidden />
                                      {t(`registry.tab.${kind}`)}
                                    </span>
                                  </td>
                                ) : null}
                                <td className="py-1 pr-2">
                                  <span
                                    className={cn(
                                      "grid size-5 place-items-center rounded-md text-[10px] font-semibold",
                                      MARK_CLASS[change.change],
                                    )}
                                  >
                                    {change.change === "added"
                                      ? t("registry.sync.mark.added")
                                      : change.change === "removed"
                                        ? t("registry.sync.mark.removed")
                                        : t("registry.sync.mark.changed")}
                                  </span>
                                </td>
                                <td className="py-1 pr-2 font-medium">{change.slug}</td>
                                <td className="py-1 pr-2">
                                  <RegistryOriginBadge origin={change.origin} />
                                </td>
                                <td className="py-1 pr-3 text-right font-mono text-text-secondary">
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
                                </td>
                              </tr>
                            ));
                          })}
                        </tbody>
                      </table>
                    </section>
                  </div>
                  <section className="flex h-full min-h-0 flex-col overflow-hidden rounded-xl border border-border-hairline">
                    <div className="flex items-center justify-between gap-2 px-3 py-2.5">
                      <h3 className="text-sm font-semibold">{t("registry.sync.lockfile")}</h3>
                      <span className="rounded-md bg-surface-docked px-1.5 py-0.5 font-mono text-xs">
                        .code/registry.lock
                      </span>
                    </div>
                    <ol className="min-h-0 flex-1 overflow-auto font-mono text-[10px] leading-4">
                      {lockfileDiff(preview.lockfileCurrent, preview.lockfileProposed).map(
                        (line) => (
                          <li
                            key={line.key}
                            className={cn(
                              "flex gap-2 px-0",
                              line.tone === "removed" && "bg-destructive/10 text-destructive",
                              line.tone === "added" && "bg-status-emerald/10 text-status-emerald",
                            )}
                          >
                            <span className="w-8 shrink-0 border-r border-border-hairline py-0.5 pr-2 text-right text-text-muted">
                              {line.number ?? ""}
                            </span>
                            <span className="min-w-0 flex-1 whitespace-nowrap py-0.5 pr-3">
                              {line.tone === "removed" ? "- " : line.tone === "added" ? "+ " : "  "}
                              {line.text}
                            </span>
                          </li>
                        ),
                      )}
                    </ol>
                    <div className="space-y-2 border-t border-border-hairline px-3 py-2.5">
                      {preview.upToDateLayers.map((layer) => {
                        const sha = lockCommitSha(preview.lockfileCurrent, layer);
                        return (
                          <p
                            key={layer}
                            className="flex items-center gap-1.5 text-xs text-text-muted"
                          >
                            <Lock className="size-3.5" aria-hidden />
                            {sha
                              ? t("registry.sync.layerStays", {
                                  layer: t(`registry.layer.${layer}`),
                                  sha,
                                })
                              : t("registry.sync.layerStaysUnknown", {
                                  layer: t(`registry.layer.${layer}`),
                                })}
                          </p>
                        );
                      })}
                      <p className="flex flex-wrap items-center gap-1.5 text-xs text-text-muted">
                        <span>{t("registry.sync.afterApplyingLabel")}</span>
                        {AFTER_PATHS.map((path) => (
                          <span
                            key={path}
                            className="rounded-md bg-surface-docked px-1.5 py-0.5 font-mono"
                          >
                            {path}
                          </span>
                        ))}
                      </p>
                    </div>
                  </section>
                </div>
              ) : null}
            </div>
            <footer className="flex items-center justify-between gap-3 border-t border-border-hairline px-5 py-3">
              <p className="flex items-center gap-1.5 text-xs text-text-muted">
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
        </SheetPrimitive.Content>
      </SheetPortal>
    </Sheet>
  );
}
