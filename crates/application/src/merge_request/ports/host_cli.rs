//! [`HostCli`].

use domain::{CodeHost, HostPerson};

/// The command line of the server, when the person has it.
#[async_trait::async_trait]
pub trait HostCli: Send + Sync {
    /// Whether it is on this computer.
    async fn is_installed(&self) -> bool;

    /// Who is signed in to a server. None when nobody is, or without the program.
    async fn person(&self, host: &CodeHost) -> Option<HostPerson>;
}
