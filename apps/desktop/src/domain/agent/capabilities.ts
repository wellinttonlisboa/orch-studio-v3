/** Capability flags exposed to clients. */
export interface AgentCapabilities {
  hooks: boolean;
  tokenStream: boolean;
  terminal: boolean;
  ruleSync: boolean;
  mcp: boolean;
  headless: boolean;
  images: boolean;
}
