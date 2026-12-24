import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createRouter, RouterProvider } from "@tanstack/react-router";
import { invoke } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { GatewaysProvider, isTauriRuntime } from "@/app/composition";
import "@/i18n";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";
import "@/styles/global.css";
import { routeTree } from "@/routeTree.gen";

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 10_000,
      retry: 1,
    },
  },
});

const router = createRouter({ routeTree });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

const mountNode = document.getElementById("root");
if (!mountNode) {
  throw new Error("Root element #root not found");
}

async function resolveAppUpdaterConfigured(): Promise<boolean> {
  if (!isTauriRuntime()) {
    return false;
  }
  try {
    return await invoke<boolean>("is_app_updater_configured");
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
              <RouterProvider router={router} />
            </GatewaysProvider>
          </TooltipProvider>
        </PresentationMotionProvider>
      </QueryClientProvider>
    </StrictMode>,
  );
}

void bootstrap(mountNode);
