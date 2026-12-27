import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

type SettingSelectProps = {
  label: string;
  value: string;
  options: readonly { value: string; label: string }[];
  onChange: (value: string) => void;
  disabled?: boolean;
  testId?: string;
};

/** Value of a setting, among a few. */
export function SettingSelect({
  label,
  value,
  options,
  onChange,
  disabled,
  testId,
}: SettingSelectProps) {
  // One that is gone, as a CLI that was removed, still shows, so it can be changed.
  const known = options.some((option) => option.value === value);
  const shown = known ? options : [...options, { value, label: value }];
  return (
    <Select value={value} onValueChange={onChange} disabled={disabled}>
      <SelectTrigger size="sm" className="w-56" aria-label={label} data-testid={testId}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {shown.map((option) => (
          <SelectItem key={option.value} value={option.value}>
            {option.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
