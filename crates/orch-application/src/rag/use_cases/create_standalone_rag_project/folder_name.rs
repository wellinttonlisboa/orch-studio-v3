//! Validation for standalone RAG folder names.

use std::path::{Component, Path};

use crate::shared::ports::PortError;

/// Rejects empty, absolute, or path-traversal folder names.
pub fn validate_folder_name(folder_name: &str) -> Result<(), PortError> {
    let trimmed = folder_name.trim();
    if trimmed.is_empty() {
        return Err(PortError::Validation("folder_name is empty".into()));
    }
    if trimmed == "." || trimmed == ".." {
        return Err(PortError::Validation("folder_name is invalid".into()));
    }
    if folder_name.contains('/') || folder_name.contains('\\') {
        return Err(PortError::Validation("folder_name must not contain path separators".into()));
    }
    if Path::new(folder_name).is_absolute() {
        return Err(PortError::Validation("folder_name must be relative".into()));
    }
    for component in Path::new(folder_name).components() {
        if matches!(component, Component::ParentDir) {
            return Err(PortError::Validation("folder_name must not contain '..'".into()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_folder_name;

    #[test]
    fn rejects_empty_and_traversal() {
        assert!(validate_folder_name("").is_err());
        assert!(validate_folder_name("   ").is_err());
        assert!(validate_folder_name(".").is_err());
        assert!(validate_folder_name("..").is_err());
        assert!(validate_folder_name("foo/bar").is_err());
        assert!(validate_folder_name(r"foo\bar").is_err());
        assert!(validate_folder_name("../escape").is_err());
    }

    #[test]
    fn accepts_simple_name() {
        assert!(validate_folder_name("my-rag-kb").is_ok());
    }
}
