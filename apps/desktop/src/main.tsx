import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createRouter, RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { GatewaysProvider } from "@/app/composition";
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

const rootElement = document.getElementById("root");
if (!rootElement) {
  throw new Error("Root element #root not found");
}

createRoot(rootElement).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <PresentationMotionProvider>
        <TooltipProvider>
          <GatewaysProvider>
            <RouterProvider router={router} />
          </GatewaysProvider>
        </TooltipProvider>
      </PresentationMotionProvider>
    </QueryClientProvider>
  </StrictMode>,
);
