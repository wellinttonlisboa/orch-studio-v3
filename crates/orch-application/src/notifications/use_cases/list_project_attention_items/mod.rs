//! Project-scoped attention queue aggregation.

/// [`ListProjectAttentionItemsHandler`].
pub mod handler;
/// Injected dependencies for the handler.
pub mod handler_dependencies;
/// Handler output type.
pub mod output;
/// Handler input type.
pub mod query;

pub use handler::ListProjectAttentionItemsHandler;
pub use handler_dependencies::ListProjectAttentionItemsDependencies;
pub use output::ListProjectAttentionItemsOutput;
pub use query::ListProjectAttentionItemsQuery;
