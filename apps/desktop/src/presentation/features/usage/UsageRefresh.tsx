import { RotateCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

type UsageRefreshProps = {
  /** What it reads. */
  label: string;
  busy: boolean;
  /** Sessions read so far, while the history of the CLIs is read. */
  sessions: number | null;
  readAtUnixMs: number | null;
  /** Slugs of the CLIs that did not answer. */
  silent: string[];
  onRefresh: () => void;
};

/** Reads again. When it was read, and who did not answer, are told to who stops on it. */
export function UsageRefresh(props: UsageRefreshProps) {
  const { label, busy, sessions, readAtUnixMs, silent, onRefresh } = props;
  const { t } = useTranslation();
  const cliName = useCliName();
  const { ago } = useFormats();
  const reading = sessions === null ? null : t("usage.history.reading", { count: sessions });
  const read = readAtUnixMs === null ? null : t("usage.refreshed", { ago: ago(readAtUnixMs) });
  return (
    <>
      <Tooltip>
        <TooltipTrigger asChild>
          {/* It stays reachable while it reads, for the tooltip to tell how far it is. */}
          <Button
            size="icon-sm"
            variant="docked"
            className="relative aria-disabled:text-text-muted"
            aria-label={label}
            aria-disabled={busy}
            onClick={() => {
              if (!busy) {
                onRefresh();
              }
            }}
            data-testid="usage-refresh"
          >
            <RotateCw className={cn("size-3.5", busy && "animate-spin")} aria-hidden />
            {silent.length > 0 && !busy ? (
              <span
                className="absolute -top-1 -right-1 size-2.5 rounded-full border-2 border-surface-canvas bg-status-amber"
                data-testid="usage-refresh-silent"
                aria-hidden
              />
            ) : null}
          </Button>
        </TooltipTrigger>
        <TooltipContent className="text-left" side="bottom" sideOffset={6}>
          <p className="font-semibold">{label}</p>
          {busy || !read ? null : <p className="opacity-80">{read}</p>}
          {reading ? <p className="opacity-80">{reading}</p> : null}
          {silent.map((slug) => (
            <p key={slug} className="opacity-80">
              {t("usage.silent", { name: cliName(slug) })}
            </p>
          ))}
        </TooltipContent>
      </Tooltip>
      <span className="sr-only" role="status" data-testid="usage-reading">
        {reading}
      </span>
    </>
  );
}
