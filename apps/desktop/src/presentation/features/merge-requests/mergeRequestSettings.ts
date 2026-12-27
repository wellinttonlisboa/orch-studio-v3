/** Refusals that only the settings of the project solve. */
export const MERGE_REQUEST_SETTINGS = {
  section: "codeHost",
  solves: [
    "merge_request.not_connected",
    "merge_request.key_refused",
    "merge_request.forbidden",
    "merge_request.project_not_found",
  ],
};
