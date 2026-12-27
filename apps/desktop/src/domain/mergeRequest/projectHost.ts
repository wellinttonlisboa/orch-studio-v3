/** The server of a project, and how this computer enters there. */
export interface ProjectHost {
  /** As `https://gitlab.example.com`. */
  address: string;
  name: string;
  /** Whether what is sent there is encrypted. */
  encrypted: boolean;
  /** Groups and name of the project there. */
  path: string;
  /** Name of the remote of Git. */
  remote: string;
  signIn: "cli" | "key" | "missing";
  person: string | null;
  /** Why the server did not take the key. */
  problem: { code: string; subject: string } | null;
  /** Whether `glab` is on this computer. */
  hasCli: boolean;
}

/** Refusals of a project that does not live in GitLab. */
const ELSEWHERE = [
  "merge_request.not_gitlab",
  "merge_request.no_remote",
  "merge_request.unknown_remote",
];

export function livesElsewhere(code: string | undefined): boolean {
  return code !== undefined && ELSEWHERE.includes(code);
}
