export type E2EEnv = {
  apiUrl: string;
  projectId: string;
  cardTitleFragment: string;
};

export const defaultE2EEnv: E2EEnv = {
  apiUrl: "http://127.0.0.1:9470",
  projectId: "e2e_sample",
  cardTitleFragment: "Quoted",
};

export function loadE2EEnv(): E2EEnv {
  return defaultE2EEnv;
}