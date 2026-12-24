import { flexRender } from "@tanstack/react-table";
import {
  getCoreRowModel,
  type LegacyColumnDef,
  legacyCreateColumnHelper,
  useLegacyTable,
} from "@tanstack/react-table/legacy";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useJournalEntries } from "@/application/useCases/journal/useJournalEntries";
import type { JournalEntry } from "@/domain/journal/journalEntry";
import { Badge } from "@/presentation/components/ui/badge";
import { Input } from "@/presentation/components/ui/input";
import { cn } from "@/presentation/lib/cn";

type JournalViewProps = {
  projectId: string | null;
  selectedEntryId: string | null;
  onSelectEntry: (entryId: string) => void;
  search: string;
  onSearchChange: (value: string) => void;
};

const columnHelper = legacyCreateColumnHelper<JournalEntry>();

export function JournalView({
  projectId,
  selectedEntryId,
  onSelectEntry,
  search,
  onSearchChange,
}: JournalViewProps) {
  const { t } = useTranslation();
  const listQuery = useJournalEntries({
    search: search.trim() || null,
    projectIds: projectId ? [projectId] : [],
    limit: 200,
    sort: null,
  });

  const columns = useMemo(
    () =>
      [
        columnHelper.accessor("commandOrTitle", {
          header: () => t("terminal.journal.colCommand"),
          cell: (info) => <span className="line-clamp-1 font-medium">{info.getValue()}</span>,
        }),
        columnHelper.accessor("actorName", {
          header: () => t("terminal.journal.colActor"),
          cell: (info) => <span className="text-muted-foreground">{info.getValue()}</span>,
        }),
        columnHelper.accessor("status", {
          header: () => t("terminal.journal.colStatus"),
          cell: (info) => (
            <Badge variant="outline" className="font-normal capitalize">
              {info.getValue()}
            </Badge>
          ),
        }),
        columnHelper.accessor("createdAtUnixMs", {
          header: () => t("terminal.journal.colWhen"),
          cell: (info) => (
            <span className="font-mono text-xs text-muted-foreground">
              {new Date(info.getValue()).toLocaleString()}
            </span>
          ),
        }),
      ] as LegacyColumnDef<JournalEntry>[],
    [t],
  );

  const rows = listQuery.data ?? [];
  const table = useLegacyTable({
    data: rows,
    columns,
    getCoreRowModel: getCoreRowModel(),
  });

  const parentRef = useRef<HTMLDivElement | null>(null);
  const tableRows = table.getRowModel().rows;
  const virtualizer = useVirtualizer({
    count: tableRows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 44,
    overscan: 8,
  });

  const headerGroup = table.getHeaderGroups()[0];

  return (
    <div className="flex h-full min-h-0 flex-col gap-2" data-testid="journal-view">
      <div className="flex items-center gap-2 px-1">
        <Input
          value={search}
          onChange={(event) => onSearchChange(event.target.value)}
          placeholder={t("terminal.journal.searchPlaceholder")}
          className="h-8 max-w-md"
          data-testid="journal-search"
        />
      </div>
      <div className="grid grid-cols-[minmax(0,2fr)_minmax(0,1fr)_auto_auto] border-b border-border px-3 py-2 text-xs font-medium text-muted-foreground">
        {headerGroup?.headers.map((header) => (
          <div key={header.id}>
            {header.isPlaceholder
              ? null
              : flexRender(header.column.columnDef.header, header.getContext())}
          </div>
        )) ?? null}
      </div>
      <div ref={parentRef} className="min-h-0 flex-1 overflow-auto">
        <div className="relative w-full" style={{ height: `${virtualizer.getTotalSize()}px` }}>
          {virtualizer.getVirtualItems().map((virtualRow) => {
            const row = tableRows[virtualRow.index];
            if (!row) {
              return null;
            }
            const entry = row.original;
            const selected = selectedEntryId === entry.id;
            return (
              <button
                key={row.id}
                type="button"
                data-index={virtualRow.index}
                ref={virtualizer.measureElement}
                className={cn(
                  "absolute left-0 grid w-full grid-cols-[minmax(0,2fr)_minmax(0,1fr)_auto_auto] items-center gap-2 border-b border-border/60 px-3 py-2 text-left text-sm hover:bg-muted/40",
                  selected && "bg-muted/60",
                )}
                style={{ transform: `translateY(${virtualRow.start}px)` }}
                onClick={() => onSelectEntry(entry.id)}
                data-testid="journal-row"
              >
                {row.getVisibleCells().map((cell) => (
                  <span key={cell.id} className="min-w-0 truncate">
                    {flexRender(cell.column.columnDef.cell, cell.getContext())}
                  </span>
                ))}
              </button>
            );
          })}
        </div>
        {!listQuery.isLoading && rows.length === 0 ? (
          <p className="p-4 text-sm text-muted-foreground">{t("terminal.journal.empty")}</p>
        ) : null}
      </div>
    </div>
  );
}
