//! Parse headless agent stream lines into domain telemetry.

mod handler;
mod output;
mod query;

pub use handler::ParseAgentTelemetryHandler;
pub use output::ParseAgentTelemetryOutput;
pub use query::ParseAgentTelemetryQuery;
