//! What is known about the projects.

mod cs_knowledge_server;
mod documents;
mod fs_project_documents;
mod learned_blocks;
mod learning_outcome_applier;
mod persistence;
mod sqlite_knowledge_index;
mod sqlite_memory_proposals;
mod sqlite_memory_uses;
mod sqlite_unanswered_searches;
mod subjects;

pub use cs_knowledge_server::CsKnowledgeServer;
pub use fs_project_documents::FsProjectDocuments;
pub use learning_outcome_applier::LearningOutcomeApplier;
pub use persistence::{
    FileAdrRepository, FileDocumentSourceRepository, FileMemoryChoicesRepository,
    FileMemoryRepository, FileRuleRepository,
};
pub use sqlite_knowledge_index::SqliteKnowledgeIndex;
pub use sqlite_memory_proposals::SqliteMemoryProposals;
pub use sqlite_memory_uses::SqliteMemoryUses;
pub use sqlite_unanswered_searches::SqliteUnansweredSearches;
pub use subjects::{CliWordFinder, LocalSubjectModel, ServiceSubjectModel, SubjectModels};
