import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import type { TerminalCommand } from "@/domain/system/terminalCommand";
import { SettingsTerminalCommandSection } from "@/presentation/features/settings/SettingsTerminalCommandSection";
import "@/i18n";

const system = {
  getTerminalCommand: vi.fn(),
  installTerminalCommand: vi.fn(),
  removeTerminalCommand: vi.fn(),
};
vi.mock("@/application/gateways", () => ({ useGateways: () => ({ system }) }));

const base: TerminalCommand = {
  name: "cs",
  state: "not_installed",
  place: "~/.local/bin/cs",
  otherProgram: null,
  pathLine: "echo 'the line' >> ~/.zshrc",
  version: "3.0.0",
};

function show(command: Partial<TerminalCommand>) {
  system.getTerminalCommand.mockResolvedValue({ ...base, ...command });
  render(
    <QueryClientProvider client={createQueryClient()}>
      <SettingsTerminalCommandSection />
    </QueryClientProvider>,
  );
}

describe("SettingsTerminalCommandSection", () => {
  beforeEach(() => vi.clearAllMocks());

  it("installs the command and says what is left to do", async () => {
    system.installTerminalCommand.mockResolvedValue({ ...base, state: "off_path" });
    show({});
    expect(await screen.findByText("~/.local/bin/cs")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Install" }));
    expect(await screen.findByText("One step left")).toBeInTheDocument();
    expect(system.installTerminalCommand).toHaveBeenCalledWith("cs");
    expect(screen.getByText("echo 'the line' >> ~/.zshrc")).toBeInTheDocument();
  });

  it("offers another name when the usual one is taken", async () => {
    system.installTerminalCommand.mockResolvedValue({ ...base, name: "studio", state: "ready" });
    show({ state: "name_taken", otherProgram: "/opt/homebrew/bin/cs" });
    expect(await screen.findByText("/opt/homebrew/bin/cs")).toBeInTheDocument();
    const field = screen.getByRole("textbox", { name: "Other name" });
    expect(field).toHaveValue("code-studio");
    fireEvent.change(field, { target: { value: "studio" } });
    fireEvent.click(screen.getByRole("button", { name: "Install with this name" }));
    expect(await screen.findByText("Working")).toBeInTheDocument();
    expect(system.installTerminalCommand).toHaveBeenCalledWith("studio");
  });

  it("removes a command that works", async () => {
    system.removeTerminalCommand.mockResolvedValue(base);
    show({ state: "ready" });
    fireEvent.click(await screen.findByRole("button", { name: "Remove" }));
    await waitFor(() => expect(screen.getByText("Not installed")).toBeInTheDocument());
  });
});
