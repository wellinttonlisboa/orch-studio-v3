import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { GatewaysProvider } from "@/app/composition";
import "@/i18n";
import { CommandPalette } from "@/presentation/components/CommandPalette";

const queryClient = new QueryClient();

describe("CommandPalette", () => {
  it("renders the trigger with shortcut hint", () => {
    render(
      <QueryClientProvider client={queryClient}>
        <GatewaysProvider>
          <CommandPalette />
        </GatewaysProvider>
      </QueryClientProvider>,
    );
    expect(screen.getByRole("button", { name: /command palette/i })).toBeTruthy();
  });
});
