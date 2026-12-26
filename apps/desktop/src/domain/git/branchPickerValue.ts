/** Strips a leading `remote/` prefix when it matches the project's default remote. */
export function branchNameFromPickerValue(
  defaultRemote: string,
  value: string | null,
): string | null {
  if (!value?.trim()) {
    return null;
  }
  const trimmed = value.trim();
  const prefix = `${defaultRemote}/`;
  if (trimmed.startsWith(prefix)) {
    return trimmed.slice(prefix.length);
  }
  return trimmed;
}

export function branchPickerDisplayValue(defaultRemote: string, branchName: string): string {
  if (branchName.includes("/")) {
    return branchName;
  }
  return `${defaultRemote}/${branchName}`;
}
