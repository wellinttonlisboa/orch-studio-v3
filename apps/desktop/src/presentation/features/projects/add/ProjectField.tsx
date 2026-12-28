import { CircleAlert } from "lucide-react";
import { type ReactNode, useId } from "react";
import { InputGroup, InputGroupInput } from "@/presentation/components/ui/input-group";
import { Label } from "@/presentation/components/ui/label";

type ProjectFieldProps = {
  label: string;
  /** Goes after the label, for what is good to know of the field. */
  hint?: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  /** Why the value does not work. */
  error?: string | null;
  disabled?: boolean;
  /** What is inside of the field, at its end. */
  children?: ReactNode;
  "data-testid"?: string;
};

/** A field of the windows where a project comes in, with its problem right below. */
export function ProjectField(props: ProjectFieldProps) {
  const { label, hint, value, onChange, placeholder, error, disabled, children } = props;
  const id = useId();
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id} className="gap-1 text-[13px] font-semibold">
        {label}
        {hint ? <span className="font-normal text-text-muted">· {hint}</span> : null}
      </Label>
      <InputGroup>
        <InputGroupInput
          id={id}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          placeholder={placeholder}
          disabled={disabled}
          aria-invalid={Boolean(error)}
          aria-describedby={error ? `${id}-error` : undefined}
          autoComplete="off"
          spellCheck={false}
          data-testid={props["data-testid"]}
        />
        {children}
      </InputGroup>
      {error ? (
        <p
          id={`${id}-error`}
          className="flex items-start gap-1.5 text-xs text-status-rose"
          role="alert"
        >
          <CircleAlert className="mt-px size-3.5 shrink-0" aria-hidden />
          {error}
        </p>
      ) : null}
    </div>
  );
}
