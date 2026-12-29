import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Skill } from "@/domain/skills/skill";
import type { SkillCatalog } from "@/domain/skills/skillCatalog";
import { SkillsFeature } from "@/presentation/features/skills/SkillsFeature";
import "@/i18n";

const skill = (slug: string, origin: Skill["origin"]): Skill => ({
  slug,
  name: slug,
  description: "",
  bodyMarkdown: "Body",
  tags: [],
  updatedAtUnixMs: 0,
  origin,
  ofComputer: true,
});

const catalog: SkillCatalog = {
  skills: [skill("ours", "code_studio"), skill("theirs", "claude_code")],
  unreadable: [{ place: ".claude/skills/binary", code: "skill.unreadable" }],
};

const view = vi.hoisted(() => ({ scope: "global" }));
const deleteGlobalSkill = vi.hoisted(() => vi.fn().mockResolvedValue(undefined));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    skills: {
      kind: "test",
      listGlobalSkills: vi.fn().mockResolvedValue(catalog),
      listSkills: vi.fn().mockResolvedValue({
        skills: [{ ...catalog.skills[0], ofComputer: false }, skill("shared", "code_studio")],
        unreadable: [],
      }),
      deleteGlobalSkill,
    },
  }),
}));

vi.mock("@/application/useCases/useFeatureScope", () => ({
  useFeatureScope: () => ({
    scope: view.scope,
    setScope: vi.fn(),
    activeProjectId: "p",
    projectLabel: "",
    canUseProjectScope: true,
  }),
}));

function show() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <SkillsFeature />
    </QueryClientProvider>,
  );
}

describe("SkillsFeature", () => {
  it("tells which skill cannot be used and why", async () => {
    show();
    const notice = await screen.findByTestId("skills-unreadable");
    expect(notice).toHaveTextContent(".claude/skills/binary");
    expect(notice).toHaveTextContent("UTF-8");
  });

  it("only offers to delete the skills of the app", async () => {
    show();
    fireEvent.click(await screen.findByRole("button", { name: /^ours/ }));
    expect(screen.getByRole("button", { name: "Delete skill" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /^theirs.*Claude Code/ }));
    expect(screen.queryByRole("button", { name: "Delete skill" })).toBeNull();
    expect(screen.getByText(/folder of another tool/)).toBeInTheDocument();
  });

  it("asks before a skill goes away with its files", async () => {
    show();
    fireEvent.click(await screen.findByRole("button", { name: /^ours/ }));
    fireEvent.click(screen.getByRole("button", { name: "Delete skill" }));
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent("scripts and references");
    expect(deleteGlobalSkill).not.toHaveBeenCalled();
    fireEvent.click(within(dialog).getByRole("button", { name: "Delete skill" }));
    await waitFor(() => expect(deleteGlobalSkill).toHaveBeenCalledWith("ours"));
  });

  it("does not offer to delete in a project what is of the computer", async () => {
    view.scope = "project";
    show();
    fireEvent.click(await screen.findByRole("button", { name: /^shared.*This computer/ }));
    expect(screen.queryByRole("button", { name: "Delete skill" })).toBeNull();
    expect(screen.getByText(/every project sees it/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /^ours/ }));
    expect(screen.getByRole("button", { name: "Delete skill" })).toBeInTheDocument();
    view.scope = "global";
  });
});
