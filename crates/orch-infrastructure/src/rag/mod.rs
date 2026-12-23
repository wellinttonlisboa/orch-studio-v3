//! RAG infrastructure adapters.

mod chunking;
mod file_rag_repository;
mod glob_filter;
mod local_rag_index;
mod rag_paths;
mod rag_stored_schema;

pub use file_rag_repository::FileRagRepository;
pub use local_rag_index::LocalRagIndex;
