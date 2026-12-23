//! [`DeviceEntropy`] using `rand`.

use orch_application::devices::ports::DeviceEntropy;
use rand::RngCore;

/// Cryptographic device id / token generation.
pub struct SecureDeviceEntropy;

impl DeviceEntropy for SecureDeviceEntropy {
    fn pairing_code(&self) -> String {
        random_token(8)
    }

    fn bearer_token(&self) -> String {
        random_token(32)
    }

    fn device_id(&self) -> String {
        format!("dev_{}", random_token(12))
    }

    fn subscription_id(&self) -> String {
        format!("sub_{}", random_token(12))
    }
}

fn random_token(byte_len: usize) -> String {
    use std::fmt::Write;

    let mut bytes = vec![0_u8; byte_len];
    rand::rng().fill_bytes(&mut bytes);
    let mut out = String::with_capacity(byte_len * 2);
    for byte in bytes {
        write!(out, "{byte:02x}").expect("hex append");
    }
    out
}
