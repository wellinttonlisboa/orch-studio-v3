import { cva, type VariantProps } from "class-variance-authority";
import { ArrowUpRight, type LucideIcon } from "lucide-react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import {
  type ProjectStartWay,
  projectStartLabelKey,
  projectStartTextKey,
} from "@/presentation/features/projects/start/projectStartWays";
import { cn } from "@/presentation/lib/cn";

const cardSurface =
  "border border-border-hairline bg-surface-elevated hover:border-accent-brand/60";

const actionCardVariants = cva(
  cn(
    cardSurface,
    "group relative shadow-sm transition-colors duration-motion-fast",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
  ),
  {
    variants: {
      variant: {
        row: "flex h-full w-full min-h-[104px] min-w-0 items-center gap-4 rounded-xl px-5 py-5 text-left",
        tile: "flex h-full w-full min-h-[132px] min-w-0 flex-col items-center justify-center gap-2.5 rounded-xl px-3 py-4 text-center",
      },
    },
    defaultVariants: {
      variant: "row",
    },
  },
);

const iconTileVariants = cva(
  "grid shrink-0 place-items-center rounded-xl bg-accent-muted text-accent-brand-bright",
  {
    variants: {
      variant: {
        row: "size-14",
        tile: "size-11",
      },
    },
    defaultVariants: {
      variant: "row",
    },
  },
);

const iconVariants = cva("", {
  variants: {
    variant: {
      row: "size-6",
      tile: "size-6",
    },
  },
  defaultVariants: {
    variant: "row",
  },
});

const arrowMotion = {
  rest: { x: 0, y: 0 },
  hover: { x: 3, y: -3 },
};

type ProjectStartActionCardProps = VariantProps<typeof actionCardVariants> & {
  way: ProjectStartWay;
  icon: LucideIcon;
  onSelect: () => void;
  "data-testid"?: string;
};

/** One way to add a project — row (Overview) or tile (Projects empty state). */
export function ProjectStartActionCard({
  way,
  icon: Icon,
  variant = "row",
  onSelect,
  "data-testid": testId,
}: ProjectStartActionCardProps) {
  const { t } = useTranslation();
  const title = t(projectStartLabelKey(way));
  return (
    <motion.button
      type="button"
      data-testid={testId}
      data-variant={variant}
      onClick={onSelect}
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.22 }}
      whileHover="hover"
      whileFocus="hover"
      className={actionCardVariants({ variant })}
      aria-label={title}
    >
      <span className={iconTileVariants({ variant })}>
        <Icon className={iconVariants({ variant })} aria-hidden />
      </span>
      {variant === "row" ? (
        <span className="min-w-0 flex-1 space-y-1 pr-8">
          <span className="block text-sm font-semibold leading-snug text-foreground">{title}</span>
          <span className="block text-[13px] leading-snug text-muted-foreground">
            {t(projectStartTextKey(way))}
          </span>
        </span>
      ) : (
        <span className="px-1 text-sm font-semibold leading-snug text-foreground">{title}</span>
      )}
      <motion.span
        className={cn(
          "pointer-events-none absolute text-muted-foreground transition-colors group-hover:text-accent-brand-bright group-focus-visible:text-accent-brand-bright",
          variant === "row" ? "right-4 top-4" : "right-2.5 top-2.5",
        )}
        variants={arrowMotion}
        transition={{ duration: 0.15 }}
        aria-hidden
      >
        <ArrowUpRight className={cn("stroke-[1.5]", variant === "row" ? "size-4" : "size-3.5")} />
      </motion.span>
    </motion.button>
  );
}

export type { ProjectStartWay };
