import { QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BootstrapRoot } from "@/app/BootstrapRoot";
import { GatewaysProvider } from "@/app/composition";
import { createQueryClient } from "@/app/queryClient";
import "@/i18n";
import { Toaster } from "@/presentation/components/ui/sonner";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";
import "@/styles/global.css";
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import "@fontsource/nunito/latin-800.css";

const queryClient = createQueryClient();

const mountNode = document.getElementById("root");
if (!mountNode) {
  throw new Error("Root element #root not found");
}

createRoot(mountNode).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <PresentationMotionProvider>
        <TooltipProvider>
          <GatewaysProvider>
            <BootstrapRoot />
            <Toaster richColors={false} closeButton position="bottom-right" />
          </GatewaysProvider>
        </TooltipProvider>
      </PresentationMotionProvider>
    </QueryClientProvider>
  </StrictMode>,
);
