import { type ReactElement, useId } from "react";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

type FormFieldProps = {
  label: string;
  value: string;
  onChange: (value: string) => void;
  /** With options, one of them; without, a text. */
  options?: readonly { value: string; label: string }[];
  type?: "text" | "number";
  mono?: boolean;
  testId?: string;
};

/** A field of the form of a command. */
export function FormField({
  label,
  value,
  onChange,
  options,
  type = "text",
  mono,
  testId,
}: FormFieldProps): ReactElement {
  const id = useId();
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {options ? (
        <Select value={value} onValueChange={onChange}>
          <SelectTrigger id={id} className="w-full" data-testid={testId}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {options.map((option) => (
              <SelectItem key={option.value} value={option.value}>
                {option.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ) : (
        <Input
          id={id}
          type={type}
          min={type === "number" ? 1 : undefined}
          className={mono ? "font-mono text-[13px] md:text-[13px]" : undefined}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          data-testid={testId}
        />
      )}
    </div>
  );
}
