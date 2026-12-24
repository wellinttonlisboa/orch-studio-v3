import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BootstrapRoot } from "@/app/BootstrapRoot";
import { GatewaysProvider, isTauriRuntime } from "@/app/composition";
import "@/i18n";
import { commands } from "@/infrastructure/generated/bindings";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";
import "@/styles/global.css";

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 10_000,
      retry: 1,
    },
  },
});

const mountNode = document.getElementById("root");
if (!mountNode) {
  throw new Error("Root element #root not found");
}

async function resolveAppUpdaterConfigured(): Promise<boolean> {
  if (!isTauriRuntime()) {
    return false;
  }
  try {
    return await commands.isAppUpdaterConfigured();
  } catch {
    return false;
  }
}

async function bootstrap(mount: HTMLElement) {
  const appUpdaterConfigured = await resolveAppUpdaterConfigured();
  createRoot(mount).render(
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <PresentationMotionProvider>
          <TooltipProvider>
            <GatewaysProvider appUpdaterConfigured={appUpdaterConfigured}>
              <BootstrapRoot />
            </GatewaysProvider>
          </TooltipProvider>
        </PresentationMotionProvider>
      </QueryClientProvider>
    </StrictMode>,
  );
}

void bootstrap(mountNode);
