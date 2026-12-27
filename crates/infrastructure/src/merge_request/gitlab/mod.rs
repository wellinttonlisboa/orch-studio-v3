//! GitLab, through its API.

mod call;
mod gitlab_api;
mod gitlab_host;
#[cfg(test)]
mod gitlab_host_test;
mod glab;
mod graphql_rows;
mod job_text;
mod key_calls;
mod queries;
mod rest_rows;

pub use gitlab_host::GitLab;
pub use glab::Glab;
