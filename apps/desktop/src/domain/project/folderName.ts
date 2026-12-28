/** Name of the last folder of a path. Empty for the root. */
export function folderName(path: string): string {
  return path.trim().split(/[\\/]/).filter(Boolean).at(-1) ?? "";
}

/** Name of a repository of GitHub, as its folder is called. Null while it is not one. */
export function repositoryName(reference: string): string | null {
  const own = reference
    .trim()
    .replace(/^(https:\/\/github\.com\/|git@github\.com:)/, "")
    .replace(/\/$/, "")
    .replace(/\.git$/, "");
  return /^[\w.-]+\/([\w.-]+)$/.exec(own)?.[1] ?? null;
}

/** A folder inside of another, written as this computer writes them. */
export function folderInside(parent: string, name: string): string {
  const between = parent.includes("\\") ? "\\" : "/";
  return `${parent.trim().replace(/[\\/]+$/, "")}${between}${name}`;
}
