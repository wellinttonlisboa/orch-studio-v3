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

const actionCardVariants = cva(
  cn(
    "group relative shadow-none transition-colors duration-motion-fast",
    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
  ),
  {
    variants: {
      variant: {
        row: cn(
          "flex h-full w-full min-h-[120px] min-w-0 items-center gap-2.5 rounded-xl border border-border-hairline bg-surface-elevated/70 px-3.5 py-4 text-left hover:border-accent-brand/60",
        ),
        tile: cn(
          "flex h-[72px] w-auto min-w-[5.375rem] max-w-[6.5rem] shrink-0 flex-col items-center justify-center gap-1 rounded-xl border border-dashed border-border-subtle bg-surface-elevated/70 px-2.5 py-2 text-center",
          "hover:border-accent-brand/60 hover:bg-accent-muted focus-visible:border-accent-brand/60 focus-visible:bg-accent-muted",
        ),
      },
    },
    defaultVariants: {
      variant: "row",
    },
  },
);

const iconTileVariants = cva("grid shrink-0 place-items-center text-accent-brand-bright", {
  variants: {
    variant: {
      row: "size-14 rounded-xl bg-accent-muted min-[1100px]:size-[72px]",
      tile: "size-auto bg-transparent",
    },
  },
  defaultVariants: {
    variant: "row",
  },
});

const iconVariants = cva("stroke-[1.75]", {
  variants: {
    variant: {
      row: "size-6 min-[1100px]:size-8",
      tile: "size-5",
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
        <span className="min-w-0 flex-1 space-y-0.5 pr-5">
          <span className="block text-base font-semibold leading-snug text-foreground">
            {title}
          </span>
          <span className="block text-sm leading-5 text-pretty text-muted-foreground">
            {t(projectStartTextKey(way))}
          </span>
        </span>
      ) : (
        <span
          className={cn(
            "px-0.5 text-xs font-medium leading-tight text-foreground",
            "group-hover:text-accent-brand-bright group-focus-visible:text-accent-brand-bright",
          )}
        >
          {title}
        </span>
      )}
      {variant === "row" ? (
        <motion.span
          className="pointer-events-none absolute right-4 top-4 text-foreground transition-colors group-hover:text-accent-brand-bright group-focus-visible:text-accent-brand-bright"
          variants={arrowMotion}
          transition={{ duration: 0.15 }}
          aria-hidden
        >
          <ArrowUpRight className="size-4 stroke-[1.5]" />
        </motion.span>
      ) : null}
    </motion.button>
  );
}

export type { ProjectStartWay };
