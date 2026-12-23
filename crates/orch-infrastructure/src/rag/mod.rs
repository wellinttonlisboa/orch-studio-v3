//! RAG infrastructure adapters.

mod chunking;
mod file_rag_repository;
mod fs_standalone_rag_project_workspace;
mod glob_filter;
mod local_rag_index;
mod rag_paths;
mod rag_stored_schema;

pub use file_rag_repository::FileRagRepository;
pub use fs_standalone_rag_project_workspace::FsStandaloneRagProjectWorkspace;
pub use local_rag_index::LocalRagIndex;

#[cfg(test)]
mod create_standalone_rag_project_integration_tests;
