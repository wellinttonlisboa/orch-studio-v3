import type { ReactNode } from "react";
import { Label } from "@/presentation/components/ui/label";

type FormFieldProps = { label: string; children: ReactNode; className?: string };

export function FormField({ label, children, className }: FormFieldProps) {
  return (
    <div className={className ?? "space-y-2"}>
      <Label>{label}</Label>
      {children}
    </div>
  );
}
