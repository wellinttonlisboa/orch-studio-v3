import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { signInCommand } from "@/presentation/features/usage/signInCommand";

/** Opens a terminal with the command that signs in to a CLI. */
export function useSignInTerminal(): (slug: string) => void {
  const { places, open } = useBottomTerminals();
  return (slug) => open(places[0] ?? { type: "home" }, signInCommand(slug));
}
