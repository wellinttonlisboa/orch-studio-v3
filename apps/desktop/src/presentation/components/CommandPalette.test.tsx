import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { GatewaysProvider } from "@/app/composition";
import "@/i18n";
import { CommandPaletteTrigger } from "@/presentation/components/CommandPalette";
import { CommandPaletteProvider } from "@/presentation/components/commandPaletteContext";

const queryClient = new QueryClient();

describe("CommandPalette", () => {
  it("renders the trigger with shortcut hint", () => {
    render(
      <QueryClientProvider client={queryClient}>
        <GatewaysProvider>
          <CommandPaletteProvider>
            <CommandPaletteTrigger />
          </CommandPaletteProvider>
        </GatewaysProvider>
      </QueryClientProvider>,
    );
    expect(screen.getByRole("button", { name: /command palette/i })).toBeTruthy();
  });
});
