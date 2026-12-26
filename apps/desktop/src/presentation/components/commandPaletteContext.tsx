import { createContext, type ReactNode, useCallback, useContext, useMemo, useState } from "react";

export type CommandPaletteMode = "default" | "projectSwitcher";

type CommandPaletteContextValue = {
  open: boolean;
  mode: CommandPaletteMode;
  setOpen: (open: boolean) => void;
  openPalette: (mode?: CommandPaletteMode) => void;
  togglePalette: (mode?: CommandPaletteMode) => void;
};

const CommandPaletteContext = createContext<CommandPaletteContextValue | null>(null);

export function CommandPaletteProvider({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState(false);
  const [mode, setMode] = useState<CommandPaletteMode>("default");

  const openPalette = useCallback((nextMode: CommandPaletteMode = "default") => {
    setMode(nextMode);
    setOpen(true);
  }, []);

  const togglePalette = useCallback(
    (nextMode: CommandPaletteMode = "default") => {
      setOpen((wasOpen) => {
        if (wasOpen && mode === nextMode) {
          return false;
        }
        setMode(nextMode);
        return true;
      });
    },
    [mode],
  );

  const value = useMemo(
    () => ({ open, mode, setOpen, openPalette, togglePalette }),
    [mode, open, openPalette, togglePalette],
  );

  return <CommandPaletteContext.Provider value={value}>{children}</CommandPaletteContext.Provider>;
}

export function useCommandPalette(): CommandPaletteContextValue {
  const ctx = useContext(CommandPaletteContext);
  if (!ctx) {
    throw new Error("useCommandPalette must be used within CommandPaletteProvider");
  }
  return ctx;
}
