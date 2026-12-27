import { type ComponentProps, useEffect, useState } from "react";
import { Input } from "@/presentation/components/ui/input";

type CommitInputProps = Omit<ComponentProps<typeof Input>, "value" | "onChange" | "onBlur"> & {
  value: string;
  /** Called when the person leaves the field or presses Enter, only if the text changed. */
  onCommit: (value: string) => void;
};

/** Text that takes effect by itself, without a save button. Esc brings the last one back. */
function CommitInput({ value, onCommit, ...props }: CommitInputProps) {
  const [text, setText] = useState(value);
  useEffect(() => setText(value), [value]);
  return (
    <Input
      {...props}
      value={text}
      onChange={(event) => setText(event.target.value)}
      onBlur={() => {
        const next = text.trim();
        // What an empty field means is up to who listens: until then, the last text is there.
        setText(next || value);
        if (next !== value) {
          onCommit(next);
        }
      }}
      onKeyDown={(event) => {
        if (event.key === "Enter" && !event.nativeEvent.isComposing) {
          event.currentTarget.blur();
        } else if (event.key === "Escape") {
          setText(value);
        }
      }}
    />
  );
}

export { CommitInput };
