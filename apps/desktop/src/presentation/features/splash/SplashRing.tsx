import { motion } from "motion/react";
import { type HTMLAttributes, type ReactNode, useId } from "react";
import { RING_STROKE } from "@/presentation/features/splash/splashRingMath";
import { cn } from "@/presentation/lib/cn";

export type SplashRingProps = {
  size: { ring: number; mark: number };
  pct: number;
  failed?: boolean;
  glow?: boolean;
  reducedMotion?: boolean;
  aria?: HTMLAttributes<HTMLDivElement>;
  children: ReactNode;
};

/** SVG progress ring around the central brand mark. */
export function SplashRing({
  size,
  pct,
  failed = false,
  glow = false,
  reducedMotion = false,
  aria,
  children,
}: SplashRingProps) {
  const gradient = `splash-ring-${useId().replace(/:/g, "")}`;
  const centre = size.ring / 2;
  const radius = centre - RING_STROKE / 2;
  const circumference = 2 * Math.PI * radius;
  const dashOffset = circumference * (1 - pct / 100);

  return (
    <div
      className={cn("relative grid shrink-0 place-items-center", failed && "text-destructive")}
      style={{ width: size.ring, height: size.ring }}
      {...aria}
    >
      {glow && (
        <motion.span
          aria-hidden="true"
          className="pointer-events-none absolute -inset-12 rounded-full bg-[radial-gradient(closest-side,color-mix(in_oklch,var(--primary)_22%,transparent),transparent)]"
          animate={reducedMotion ? undefined : { opacity: [0.45, 0.85] }}
          transition={
            reducedMotion
              ? undefined
              : { duration: 2.4, repeat: Number.POSITIVE_INFINITY, repeatType: "mirror" }
          }
        />
      )}
      <svg
        className="absolute inset-0 overflow-visible"
        width={size.ring}
        height={size.ring}
        viewBox={`0 0 ${size.ring} ${size.ring}`}
        aria-hidden="true"
      >
        <defs>
          <linearGradient id={gradient} x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" stopColor="var(--primary)" />
            <stop offset="1" stopColor="var(--accent-brand)" />
          </linearGradient>
        </defs>
        <circle
          className="stroke-border"
          cx={centre}
          cy={centre}
          r={radius}
          fill="none"
          strokeWidth={RING_STROKE}
        />
        <motion.circle
          data-testid="splash-ring-fill"
          data-pct={pct}
          data-failed={failed}
          cx={centre}
          cy={centre}
          r={radius}
          fill="none"
          strokeWidth={RING_STROKE}
          strokeLinecap="round"
          stroke={failed ? "var(--destructive)" : `url(#${gradient})`}
          strokeDasharray={circumference}
          transform={`rotate(-90 ${centre} ${centre})`}
          initial={false}
          animate={{
            strokeDashoffset: dashOffset,
            opacity: pct > 0 ? 1 : 0,
          }}
          transition={reducedMotion ? { duration: 0 } : { duration: 0.3, ease: [0.4, 0, 0.2, 1] }}
        />
      </svg>
      {children}
    </div>
  );
}
