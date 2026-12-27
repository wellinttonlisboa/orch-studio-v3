//! Knowledge bounded context (ADRs, rules, memories).

#![allow(missing_docs)]

mod adr;
mod adr_id;
mod adr_record;
mod adr_status;
mod error;
mod memory_id;
mod project_memory;
mod project_memory_record;
mod project_rule;
mod project_rule_record;
mod rule_id;
mod rule_scope;
mod rule_severity;

pub use adr::Adr;
pub use adr_id::AdrId;
pub use adr_record::AdrRecord;
pub use adr_status::AdrStatus;
pub use error::KnowledgeError;
pub use memory_id::MemoryId;
pub use project_memory::ProjectMemory;
pub use project_memory_record::ProjectMemoryRecord;
pub use project_rule::ProjectRule;
pub use project_rule_record::ProjectRuleRecord;
pub use rule_id::RuleId;
pub use rule_scope::RuleScope;
pub use rule_severity::RuleSeverity;
