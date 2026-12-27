//! Cryptographic randomness for pairing codes and bearer tokens.

/// Generates unpredictable device credentials (implemented in infrastructure).
pub trait DeviceEntropy: Send + Sync {
    /// Short pairing code for operator display.
    fn pairing_code(&self) -> String;

    /// High-entropy bearer token returned once to the client.
    fn bearer_token(&self) -> String;

    /// New device id slug.
    fn device_id(&self) -> String;

    /// Id for a push subscription row.
    fn subscription_id(&self) -> String;
}
