import { useNavigate } from "@tanstack/react-router";
import { Bell } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAcknowledgeAttentionItem } from "@/application/useCases/notifications/useAcknowledgeAttentionItem";
import { useProjectAttentionItems } from "@/application/useCases/notifications/useProjectAttentionItems";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

type AttentionPopoverProps = {
  projectId: string;
  collapsed?: boolean;
};

const ALL_SEVERITIES = "all";

function attentionItemLabel(
  item: AttentionItem,
  t: (key: string, opts?: { title: string }) => string,
) {
  const key = `attention.item.${item.kind}`;
  return t(key, { title: item.title });
}

export function AttentionPopover({ projectId, collapsed = false }: AttentionPopoverProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const attentionQuery = useProjectAttentionItems(projectId);
  const ackMutation = useAcknowledgeAttentionItem(projectId);
  const [open, setOpen] = useState(false);
  const [filter, setFilter] = useState("");
  const [severity, setSeverity] = useState(ALL_SEVERITIES);

  const openItems = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return (attentionQuery.data ?? [])
      .filter((item) => item.acknowledgedAtUnixMs == null)
      .filter((item) => (severity === ALL_SEVERITIES ? true : item.severity === severity))
      .filter((item) => (q ? item.title.toLowerCase().includes(q) : true));
  }, [attentionQuery.data, filter, severity]);

  const count = openItems.length;

  const openItem = (item: AttentionItem) => {
    if (item.cardId) {
      void navigate({
        to: "/board/$cardId",
        params: { cardId: item.cardId },
        search: item.targetTab ? { tab: item.targetTab } : {},
      });
    } else {
      void navigate({ to: item.targetRoute });
    }
    setOpen(false);
  };

  const label = t("attention.openQueue");

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          variant="ghost"
          size={collapsed ? "icon-sm" : "sm"}
          className="w-full justify-start gap-2"
          data-testid="attention-popover-trigger"
          aria-label={label}
        >
          <Bell className="size-4" aria-hidden />
          {collapsed ? (
            <span className="sr-only">{label}</span>
          ) : (
            <span className="truncate">{label}</span>
          )}
          {count > 0 ? (
            <Badge variant="secondary" className="ml-auto">
              {count}
            </Badge>
          ) : null}
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-80 p-0" align="start" data-testid="attention-popover">
        <div className="space-y-2 border-b border-border-hairline p-3">
          <p className="text-sm font-medium">{t("attention.title")}</p>
          <Input
            value={filter}
            onChange={(event) => setFilter(event.target.value)}
            placeholder={t("attention.filterPlaceholder")}
            data-testid="attention-filter"
          />
          <Select value={severity} onValueChange={setSeverity}>
            <SelectTrigger size="sm" aria-label={t("attention.severityFilter")}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ALL_SEVERITIES}>{t("attention.severity.all")}</SelectItem>
              <SelectItem value="critical">{t("attention.severity.critical")}</SelectItem>
              <SelectItem value="warning">{t("attention.severity.warning")}</SelectItem>
              <SelectItem value="info">{t("attention.severity.info")}</SelectItem>
            </SelectContent>
          </Select>
        </div>
        <ScrollArea className="max-h-72">
          <ul className="divide-y divide-border-hairline" data-testid="attention-list">
            {attentionQuery.isLoading ? (
              <li className="px-3 py-4 text-sm text-text-secondary">{t("state.loading")}</li>
            ) : null}
            {openItems.map((item) => (
              <li key={item.id} className="space-y-2 px-3 py-3">
                <button
                  type="button"
                  className="w-full text-left text-sm font-medium hover:underline"
                  data-testid="attention-item-open"
                  onClick={() => openItem(item)}
                >
                  {attentionItemLabel(item, t)}
                </button>
                <div className="flex items-center justify-between gap-2">
                  <Badge variant="outline" className="text-[10px]">
                    {t(`settings.attention.kind.${item.kind}`, { defaultValue: item.kind })}
                  </Badge>
                  <Button
                    type="button"
                    variant="outline"
                    size="xs"
                    data-testid="attention-ack"
                    disabled={ackMutation.isPending}
                    onClick={() => void ackMutation.mutateAsync(item.id)}
                  >
                    {t("attention.acknowledge")}
                  </Button>
                </div>
              </li>
            ))}
            {!attentionQuery.isLoading && openItems.length === 0 ? (
              <li className="px-3 py-6 text-center text-sm text-text-secondary">
                {t("attention.empty")}
              </li>
            ) : null}
          </ul>
        </ScrollArea>
      </PopoverContent>
    </Popover>
  );
}
