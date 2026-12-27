import { cva, type VariantProps } from "class-variance-authority";
import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

const noticeVariants = cva("flex flex-wrap items-start gap-3 rounded-xl border px-4 py-3", {
  variants: {
    tone: {
      you: "border-status-amber/35 bg-linear-to-r from-status-amber/12 to-transparent",
      next: "border-accent-brand/40 bg-linear-to-r from-accent-brand/12 to-transparent",
      error: "border-status-rose/35 bg-linear-to-r from-status-rose/12 to-transparent",
      neutral: "border-border-hairline bg-surface-elevated",
    },
  },
  defaultVariants: { tone: "neutral" },
});

const iconTone = {
  you: "bg-status-amber/18 text-status-amber",
  next: "bg-accent-brand/18 text-accent-brand-bright",
  error: "bg-status-rose/18 text-status-rose",
  neutral: "bg-surface-interactive text-text-secondary",
} as const;

type NoticeProps = VariantProps<typeof noticeVariants> & {
  icon: LucideIcon;
  title: ReactNode;
  children?: ReactNode;
  actions?: ReactNode;
  className?: string;
  role?: "status" | "alert";
  "data-testid"?: string;
};

/** Says what happened or what comes next, with what can be done about it. */
function Notice({ icon: Icon, tone, title, children, actions, className, ...props }: NoticeProps) {
  return (
    <div data-slot="notice" className={cn(noticeVariants({ tone }), className)} {...props}>
      <span
        className={cn(
          "flex size-8 shrink-0 items-center justify-center rounded-[9px]",
          iconTone[tone ?? "neutral"],
        )}
      >
        <Icon className="size-4" aria-hidden />
      </span>
      <div className="min-w-48 flex-1 self-center">
        <p className="text-[14.5px] font-semibold text-text-primary">{title}</p>
        {children ? <div className="text-[13px] text-text-secondary">{children}</div> : null}
      </div>
      {actions ? (
        <div className="ml-auto flex shrink-0 flex-wrap gap-2 self-center">{actions}</div>
      ) : null}
    </div>
  );
}

export { Notice };
