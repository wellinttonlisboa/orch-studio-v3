import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { TERMINALS_KEY } from "@/application/useCases/terminal/useTerminals";
import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";

type Wanted = {
  place: TerminalPlace;
  /** Typed as soon as it opens. The person still sees it, and can stop it. */
  command?: string;
};

/** Opens a terminal in the folder where the person is. */
export function useOpenTerminal() {
  const { terminal } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async ({ place, command }: Wanted) => {
      const opened = await terminal.open(place);
      if (command) {
        await terminal.write(opened.id, `${command}\r`);
      }
      return opened;
    },
    onSuccess: (opened) => {
      client.setQueryData<Terminal[]>(TERMINALS_KEY, (all) => [...(all ?? []), opened]);
    },
  });
}
