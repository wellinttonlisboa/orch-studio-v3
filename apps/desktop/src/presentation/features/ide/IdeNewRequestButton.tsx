import { ChevronDown, Columns3, MessageSquare, Plus, Zap } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { RequestWorkType } from "@/domain/requestQueue/queuedRequest";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";

const ITEMS: {
  type: RequestWorkType;
  icon: typeof Columns3;
  title: string;
  desc: string;
  chord: string;
}[] = [
  {
    type: "card",
    icon: Columns3,
    title: "ide.request.card",
    desc: "ide.request.menuCard",
    chord: "ide.request.chord1",
  },
  {
    type: "chat",
    icon: MessageSquare,
    title: "ide.request.chat",
    desc: "ide.request.menuChat",
    chord: "ide.request.chord2",
  },
  {
    type: "quick_task",
    icon: Zap,
    title: "ide.request.quick",
    desc: "ide.request.menuQuick",
    chord: "ide.request.chord3",
  },
];

export function IdeNewRequestButton() {
  const { t } = useTranslation();
  const openComposer = useIdeStore((s) => s.openComposer);
  const [open, setOpen] = useState(false);

  return (
    <div className="inline-flex h-[26px] items-stretch overflow-hidden rounded-md bg-accent-brand text-[11.5px] font-semibold text-accent-brand-foreground">
      <button
        type="button"
        className="inline-flex items-center gap-1 px-2"
        data-testid="ide-new-request"
        onClick={() => openComposer("chat")}
      >
        <Plus className="size-3.5" aria-hidden />
        {t("ide.request.new")}
        <span className="ml-0.5 font-normal opacity-90">{t("ide.request.shortcut")}</span>
      </button>
      <DropdownMenu open={open} onOpenChange={setOpen}>
        <DropdownMenuTrigger asChild>
          <button
            type="button"
            aria-label={t("ide.request.chooseType")}
            data-testid="ide-new-request-menu"
            className={cn(
              "grid w-6 place-items-center border-l border-white/40",
              open && "bg-black/15",
            )}
          >
            <ChevronDown className="size-3.5" aria-hidden />
          </button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-[356px] p-1.5">
          <p className="px-2 py-1 text-[10.5px] font-semibold text-text-muted">
            {t("ide.request.new")}
          </p>
          {ITEMS.map((item) => {
            const Icon = item.icon;
            return (
              <DropdownMenuItem
                key={item.type}
                className={cn("items-start gap-2.5 p-2", item.type === "chat" && "bg-accent-muted")}
                data-testid={`ide-new-request-${item.type}`}
                onSelect={() => openComposer(item.type)}
              >
                <span className="grid size-7 place-items-center rounded-md border border-border-hairline bg-surface-canvas text-text-muted">
                  <Icon className="size-3.5" aria-hidden />
                </span>
                <span className="min-w-0 flex-1">
                  <span className="flex items-center justify-between text-[12.5px] font-semibold">
                    {t(item.title)}
                    <span className="text-[10.5px] font-normal text-text-muted">
                      {t(item.chord)}
                    </span>
                  </span>
                  <span className="mt-0.5 block text-[11px] text-text-muted">{t(item.desc)}</span>
                </span>
              </DropdownMenuItem>
            );
          })}
          <p className="px-2 py-1.5 text-[10.5px] leading-relaxed text-text-muted">
            {t("ide.request.menuNote")}
          </p>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
