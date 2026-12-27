//! Files that may have a credential inside.

/// Names that usually have a credential inside.
const NAMES: [&str; 11] = [
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".pgpass",
    ".htpasswd",
    "credentials",
    "credentials.json",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "id_rsa",
];
const ENDINGS: [&str; 8] = [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore", ".tfvars", ".ppk"];
/// An example is made to be shared.
const EXAMPLES: [&str; 5] = [".example", ".sample", ".template", ".dist", ".defaults"];

/// Whether the name of a file says that a credential may be inside. The content is not read.
#[must_use]
pub fn may_have_secret(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path).to_ascii_lowercase();
    let ends = |all: &[&str]| all.iter().any(|own| name.ends_with(own));
    if ends(&EXAMPLES) {
        return false;
    }
    let stem = name.split('.').next().unwrap_or_default();
    name == ".env"
        || name.starts_with(".env.")
        || ends(&[".env"])
        || NAMES.contains(&name.as_str())
        || ends(&ENDINGS)
        || ["secret", "secrets", "service-account"].contains(&stem)
            && ends(&[".json", ".yml", ".yaml", ".toml"])
}
