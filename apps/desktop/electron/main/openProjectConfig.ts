import path from "node:path";
import { shell } from "electron";

/** Only this file of a project is opened, whatever the page asks. */
const CONFIG = path.join(".code", "project.toml");

/** Opens the file of a project in the editor of the system, or shows where it is without one. */
export async function openProjectConfig(projectPath: unknown): Promise<void> {
  if (typeof projectPath !== "string" || !path.isAbsolute(projectPath)) {
    throw new TypeError("openProjectConfig requires the absolute path of a project");
  }
  const file = path.join(projectPath, CONFIG);
  const failure = await shell.openPath(file);
  if (failure !== "") {
    shell.showItemInFolder(file);
  }
}
