//! [`RequestSource`].

/// Where a request says it comes from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestSource {
    /// Host the client addressed, with its optional port.
    pub host: Option<String>,
    /// Origin of the page that sent it; browsers omit it on some plain requests.
    pub origin: Option<String>,
    /// The browser flagged the request as started by another origin.
    pub cross_origin: bool,
}
