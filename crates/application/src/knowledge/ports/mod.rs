//! Knowledge outbound ports.

mod adr_repository;
mod document_source_repository;
mod knowledge_index;
mod knowledge_server;
mod memory_choices_repository;
mod memory_proposals;
mod memory_repository;
mod memory_uses;
mod project_documents;
mod rule_repository;
mod subject_model;
mod unanswered_searches;
mod word_finder;

pub use adr_repository::AdrRepository;
pub use document_source_repository::DocumentSourceRepository;
pub use knowledge_index::{
    IndexedKnowledge, KnowledgeIndex, KnowledgeKey, NearPieces, UnreadPiece,
};
pub use knowledge_server::KnowledgeServer;
pub use memory_choices_repository::MemoryChoicesRepository;
pub use memory_proposals::MemoryProposals;
pub use memory_repository::MemoryRepository;
pub use memory_uses::MemoryUses;
pub use project_documents::{ProjectDocument, ProjectDocuments};
pub use rule_repository::ProjectRuleRepository;
pub use subject_model::{LocalModel, LocalModelState, ReadFor, SubjectModel, SubjectTexts};
pub use unanswered_searches::UnansweredSearches;
pub use word_finder::WordFinder;
