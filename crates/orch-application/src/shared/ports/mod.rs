//! Shared outbound ports.

mod clock;
mod clock_millis;
mod port_error;

pub use clock::Clock;
pub use clock_millis::domain_unix_ms;
pub use port_error::PortError;
