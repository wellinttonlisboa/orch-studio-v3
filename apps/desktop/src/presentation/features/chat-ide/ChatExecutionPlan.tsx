import { CheckCircle2, Circle, ListTodo, Loader } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

type ChatExecutionPlanProps = {
  items: { text: string; done: boolean; active: boolean }[];
};

/** Execution plan, kept in step with the card tasks. */
export function ChatExecutionPlan({ items }: ChatExecutionPlanProps) {
  const { t } = useTranslation();
  const done = items.filter((item) => item.done).length;
  const percent = items.length === 0 ? 0 : Math.round((done / items.length) * 100);
  return (
    <Card
      className="gap-1 rounded-[7px] border border-border-hairline bg-surface-elevated px-2.5 py-1.5 shadow-none"
      data-testid="chat-ide-plan"
    >
      <div className="mb-1 flex items-center justify-between text-[11px] font-semibold">
        <span className="inline-flex items-center gap-1.5">
          <ListTodo className="size-3" aria-hidden />
          {t("chatIde.plan", { done, total: items.length })}
        </span>
        <span className="font-mono text-[10px] text-accent-brand">
          {t("chatIde.planPercent", { percent })}
        </span>
      </div>
      <div className="grid grid-cols-2 gap-x-3 gap-y-0.5 text-[10.5px]">
        {items.map((item) => (
          <div
            key={item.text}
            className={cn(
              "flex items-center gap-1.5 text-text-muted",
              item.active &&
                "col-span-2 font-medium text-accent-brand underline decoration-accent-brand/40 underline-offset-2",
            )}
            data-testid={item.active ? "chat-ide-plan-pending" : "chat-ide-plan-item"}
          >
            {item.done ? (
              <CheckCircle2 className="size-3 text-status-emerald" aria-hidden />
            ) : item.active ? (
              <Loader className="size-3" aria-hidden />
            ) : (
              <Circle className="size-3" aria-hidden />
            )}
            {item.text}
          </div>
        ))}
      </div>
    </Card>
  );
}
