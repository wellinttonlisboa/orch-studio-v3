import { createContext, type ReactNode, useContext, useMemo } from "react";
import { selectTransport } from "@/adapters/selectTransport";
import type { StudioTransport } from "@/application/ports";

const StudioTransportContext = createContext<StudioTransport | null>(null);

export function StudioProvider({ children }: { children: ReactNode }) {
  const transport = useMemo(() => selectTransport(), []);
  return (
    <StudioTransportContext.Provider value={transport}>{children}</StudioTransportContext.Provider>
  );
}

export function useStudioTransport(): StudioTransport {
  const ctx = useContext(StudioTransportContext);
  if (!ctx) {
    throw new Error("useStudioTransport must be used within StudioProvider");
  }
  return ctx;
}
