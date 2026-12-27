//! Knowledge bounded context (ADRs, rules, memories).

#![allow(missing_docs)]

mod adr;
mod adr_id;
mod adr_record;
mod adr_status;
mod document_sources;
mod error;
mod holds_credential;
mod knowledge_piece;
mod knowledge_source;
mod learn_mode;
mod learning_request;
mod memory;
mod memory_choices;
mod memory_id;
mod memory_kind;
mod memory_owner;
mod memory_proposal;
mod memory_use;
mod project_rule;
mod project_rule_record;
mod recalled_piece;
mod rule_id;
mod rule_scope;
mod rule_severity;
mod search_words;
mod split_document;

pub use adr::Adr;
pub use adr_id::AdrId;
pub use adr_record::AdrRecord;
pub use adr_status::AdrStatus;
pub use document_sources::DocumentSources;
pub use error::KnowledgeError;
pub use holds_credential::holds_credential;
pub use knowledge_piece::{KnowledgeHit, KnowledgePiece};
pub use knowledge_source::KnowledgeSource;
pub use learn_mode::LearnMode;
pub use learning_request::{LEARNED_BLOCK, learning_request};
pub use memory::Memory;
pub use memory_choices::MemoryChoices;
pub use memory_id::MemoryId;
pub use memory_kind::MemoryKind;
pub use memory_owner::MemoryOwner;
pub use memory_proposal::MemoryProposal;
pub use memory_use::MemoryUse;
pub use project_rule::ProjectRule;
pub use project_rule_record::ProjectRuleRecord;
pub use recalled_piece::{RecalledPiece, recalled_text};
pub use rule_id::RuleId;
pub use rule_scope::RuleScope;
pub use rule_severity::RuleSeverity;
pub use search_words::SearchWords;
pub use split_document::split_document;
