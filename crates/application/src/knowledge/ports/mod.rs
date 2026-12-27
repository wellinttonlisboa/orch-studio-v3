//! Knowledge outbound ports.

mod adr_repository;
mod document_source_repository;
mod knowledge_index;
mod memory_choices_repository;
mod memory_proposals;
mod memory_repository;
mod memory_uses;
mod project_documents;
mod rule_repository;

pub use adr_repository::AdrRepository;
pub use document_source_repository::DocumentSourceRepository;
pub use knowledge_index::{IndexedKnowledge, KnowledgeIndex, KnowledgeKey};
pub use memory_choices_repository::MemoryChoicesRepository;
pub use memory_proposals::MemoryProposals;
pub use memory_repository::MemoryRepository;
pub use memory_uses::MemoryUses;
pub use project_documents::{ProjectDocument, ProjectDocuments};
pub use rule_repository::ProjectRuleRepository;
