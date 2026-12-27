import { describe, expect, it } from "vitest";
import {
  countChoices,
  type ProjectOverrides,
  projectsThatChose,
} from "@/domain/settings/projectOverrides";

const project = (projectId: string, settings: string[]): ProjectOverrides => ({
  projectId,
  name: projectId,
  settings,
  commandsToConfirm: 0,
});

describe("projectOverrides", () => {
  const all = [project("a", ["git.remote", "stage.implement"]), project("b", ["git.remote"])];

  it("finds the projects that chose a setting", () => {
    expect(projectsThatChose(all, "git.remote").map((own) => own.projectId)).toEqual(["a", "b"]);
    expect(projectsThatChose(all, "stage.implement").map((own) => own.projectId)).toEqual(["a"]);
    expect(projectsThatChose(all, "git")).toEqual([]);
  });

  it("counts the choices of a section", () => {
    expect(countChoices(all[0], ["conversation.", "stage."])).toBe(1);
    expect(countChoices(undefined, ["git."])).toBe(0);
  });
});
