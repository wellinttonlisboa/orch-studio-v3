import type { ReactNode } from "react";
import { Label } from "@/presentation/components/ui/label";

type LabeledSlotProps = { label: string; children: ReactNode; className?: string };

/** Label above a slotted control. */
export function LabeledSlot({ label, children, className }: LabeledSlotProps) {
  return (
    <div className={className ?? "space-y-2"}>
      <Label>{label}</Label>
      {children}
    </div>
  );
}
