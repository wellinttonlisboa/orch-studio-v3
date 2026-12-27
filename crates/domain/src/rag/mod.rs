//! RAG bounded context (config, index status, chunks, search hits).

mod error;
mod rag_chunk;
mod rag_config;
mod rag_index_status;
mod rag_search_hit;

pub use error::RagError;
pub use rag_chunk::RagChunk;
pub use rag_config::RagConfig;
pub use rag_index_status::RagIndexStatus;
pub use rag_search_hit::{RagSearchHit, RagSourceKind};
