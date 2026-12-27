//! [`ClientIdentity`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Who Code Studio is for a service, and how it proves it.
#[derive(Clone, Serialize, Deserialize)]
pub struct ClientIdentity {
    pub id: String,
    pub secret: Option<String>,
    /// Whether the secret goes in the header instead of the form.
    pub basic: bool,
}

impl ClientIdentity {
    /// Adds the identity to a form, or returns it for the header.
    pub fn identify(&self, form: &mut BTreeMap<&str, String>) -> Option<(&str, &str)> {
        match &self.secret {
            Some(secret) if self.basic => return Some((&self.id, secret)),
            Some(secret) => {
                form.insert("client_secret", secret.clone());
            }
            None => {}
        }
        form.insert("client_id", self.id.clone());
        None
    }
}
