//! Glob include/exclude matching.

use globset::{Glob, GlobSet, GlobSetBuilder};

use orch_application::shared::ports::PortError;

pub(crate) struct GlobFilter {
    include: GlobSet,
    exclude: GlobSet,
}

impl GlobFilter {
    pub(crate) fn build(
        include_globs: &[String],
        exclude_globs: &[String],
    ) -> Result<Self, PortError> {
        let include = build_set(include_globs, "include")?;
        let exclude = build_set(exclude_globs, "exclude")?;
        Ok(Self { include, exclude })
    }

    pub(crate) fn matches(&self, relative_path: &str) -> bool {
        self.include.is_match(relative_path) && !self.exclude.is_match(relative_path)
    }
}

fn build_set(patterns: &[String], label: &str) -> Result<GlobSet, PortError> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = Glob::new(pattern)
            .map_err(|e| PortError::Repository(format!("invalid {label} glob {pattern}: {e}")))?;
        builder.add(glob);
    }
    builder.build().map_err(|e| PortError::Repository(format!("build {label} glob set: {e}")))
}
