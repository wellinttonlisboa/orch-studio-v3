//! Concrete [`AgentProvider`] adapters for known coding CLIs.

use async_trait::async_trait;
use orch_application::dto::{AgentCapabilitiesDto, DetectedAgentDto};
use orch_application::ports::AgentProvider;
use orch_application::ports::{
    PortError, SupportsHooks, SupportsRuleSync, SupportsTerminalMod, SupportsTokenStream,
};
use orch_domain::{AgentCapabilities, AgentKind};

use super::detector::detect_binary;

macro_rules! define_agent_adapter {
    (
        $struct_name:ident,
        $kind:expr,
        $caps:expr,
        binaries: [$($bin:literal),+ $(,)?],
        hooks: $hooks:expr,
        token_stream: $token:expr,
        terminal: $term:expr,
        rule_sync: $rules:expr
    ) => {
        /// Agent adapter generated for a known CLI.
        #[derive(Debug, Clone, Copy)]
        pub struct $struct_name;

        #[async_trait]
        impl AgentProvider for $struct_name {
            fn kind(&self) -> AgentKind {
                $kind
            }

            fn declared_capabilities(&self) -> AgentCapabilities {
                $caps
            }

            async fn detect(&self) -> Result<DetectedAgentDto, PortError> {
                let probe = detect_binary(&[$($bin),+]).await?;
                Ok(DetectedAgentDto {
                    kind: $kind.as_str().to_owned(),
                    display_name: $kind.display_name().to_owned(),
                    executable_path: probe
                        .executable_path
                        .as_ref()
                        .map(|p| p.display().to_string()),
                    version: probe.version,
                    installed: probe.installed,
                    capabilities: AgentCapabilitiesDto::from($caps),
                })
            }
        }

        impl SupportsHooks for $struct_name {
            fn supports_hooks(&self) -> bool {
                $hooks
            }
        }

        impl SupportsTokenStream for $struct_name {
            fn supports_token_stream(&self) -> bool {
                $token
            }
        }

        impl SupportsTerminalMod for $struct_name {
            fn supports_terminal(&self) -> bool {
                $term
            }
        }

        impl SupportsRuleSync for $struct_name {
            fn supports_rule_sync(&self) -> bool {
                $rules
            }
        }
    };
}

define_agent_adapter!(
    ClaudeCodeAdapter,
    AgentKind::ClaudeCode,
    AgentCapabilities::HOOKS
        | AgentCapabilities::TOKEN_STREAM
        | AgentCapabilities::TERMINAL
        | AgentCapabilities::RULE_SYNC
        | AgentCapabilities::MCP
        | AgentCapabilities::HEADLESS,
    binaries: ["claude", "claude-code"],
    hooks: true,
    token_stream: true,
    terminal: true,
    rule_sync: true
);

define_agent_adapter!(
    CodexCliAdapter,
    AgentKind::CodexCli,
    AgentCapabilities::TOKEN_STREAM | AgentCapabilities::HEADLESS | AgentCapabilities::MCP,
    binaries: ["codex"],
    hooks: false,
    token_stream: true,
    terminal: false,
    rule_sync: false
);

define_agent_adapter!(
    CursorCliAdapter,
    AgentKind::CursorCli,
    AgentCapabilities::TOKEN_STREAM
        | AgentCapabilities::TERMINAL
        | AgentCapabilities::RULE_SYNC
        | AgentCapabilities::MCP
        | AgentCapabilities::HEADLESS,
    binaries: ["cursor-agent", "agent"],
    hooks: false,
    token_stream: true,
    terminal: true,
    rule_sync: true
);

define_agent_adapter!(
    OpenCodeAdapter,
    AgentKind::OpenCode,
    AgentCapabilities::TOKEN_STREAM | AgentCapabilities::HEADLESS,
    binaries: ["opencode"],
    hooks: false,
    token_stream: true,
    terminal: false,
    rule_sync: false
);

define_agent_adapter!(
    GeminiCliAdapter,
    AgentKind::GeminiCli,
    AgentCapabilities::TOKEN_STREAM | AgentCapabilities::HEADLESS | AgentCapabilities::MCP,
    binaries: ["gemini"],
    hooks: false,
    token_stream: true,
    terminal: false,
    rule_sync: false
);

define_agent_adapter!(
    KiroAdapter,
    AgentKind::Kiro,
    AgentCapabilities::TOKEN_STREAM | AgentCapabilities::TERMINAL | AgentCapabilities::HEADLESS,
    binaries: ["kiro"],
    hooks: false,
    token_stream: true,
    terminal: true,
    rule_sync: false
);

define_agent_adapter!(
    GenericFallbackAdapter,
    AgentKind::Generic,
    AgentCapabilities::generic_fallback(),
    binaries: ["orch-generic-agent"],
    hooks: false,
    token_stream: false,
    terminal: false,
    rule_sync: false
);

/// All first-party adapters in registration order.
#[must_use]
pub fn all_adapters() -> Vec<Box<dyn AgentProvider>> {
    vec![
        Box::new(ClaudeCodeAdapter),
        Box::new(CodexCliAdapter),
        Box::new(CursorCliAdapter),
        Box::new(OpenCodeAdapter),
        Box::new(GeminiCliAdapter),
        Box::new(KiroAdapter),
        Box::new(GenericFallbackAdapter),
    ]
}
