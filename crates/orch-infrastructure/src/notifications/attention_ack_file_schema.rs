use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttentionAckFile {
    pub acknowledged_at_unix_ms: BTreeMap<String, i64>,
}
