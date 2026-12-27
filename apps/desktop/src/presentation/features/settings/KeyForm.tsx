import { type FormEvent, useState } from "react";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";

type KeyFormProps = {
  label: string;
  placeholder: string;
  /** What the button does. */
  action: string;
  busy: boolean;
  /** Calls `onKept` when the key was taken. */
  onSend: (key: string, onKept: () => void) => void;
  "data-testid"?: string;
};

/** Takes a key without showing it, and forgets it when it was kept. */
export function KeyForm({ label, placeholder, action, busy, onSend, ...props }: KeyFormProps) {
  const [key, setKey] = useState("");
  const send = (event: FormEvent) => {
    event.preventDefault();
    onSend(key.trim(), () => setKey(""));
  };
  return (
    <form className="flex items-center gap-2" onSubmit={send}>
      <Input
        type="password"
        autoComplete="off"
        className="h-8 w-[240px]"
        aria-label={label}
        placeholder={placeholder}
        value={key}
        onChange={(event) => setKey(event.target.value)}
        data-testid={props["data-testid"]}
      />
      <Button type="submit" size="sm" disabled={key.trim() === "" || busy}>
        {action}
      </Button>
    </form>
  );
}
