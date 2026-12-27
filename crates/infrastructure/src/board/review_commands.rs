//! [`ReviewCommands`].

use std::path::Path;

use domain::TestLevel;
use serde_json::Value;

/// What `npm init` writes when a project has no tests.
const NO_TESTS: &str = "no test specified";

/// Commands that check a project, from the files at its root.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct ReviewCommands {
    unit: Vec<String>,
    integration: Vec<String>,
    e2e: Vec<String>,
    scan: Vec<String>,
}

impl ReviewCommands {
    /// Looks for every stack: a project may have more than one.
    pub(super) fn of(root: &Path) -> Self {
        let mut found = Self::default();
        found.add_rust(root);
        found.add_node(root);
        found.add_python(root);
        found.add_go(root);
        found.add_java(root);
        found.add_dotnet(root);
        found
    }

    /// Commands that run the tests of a level. None when the project has none that is known.
    pub(super) fn tests(&self, level: TestLevel) -> &[String] {
        match level {
            TestLevel::Unit => &self.unit,
            TestLevel::Integration => &self.integration,
            TestLevel::E2e => &self.e2e,
        }
    }

    /// Commands that look for problems without running the project.
    pub(super) fn scan(&self) -> &[String] {
        &self.scan
    }

    fn add_rust(&mut self, root: &Path) {
        if has(root, "Cargo.toml") {
            self.unit.push("cargo test --workspace".to_owned());
            self.scan.push("cargo clippy --workspace --all-targets -- -D warnings".to_owned());
        }
    }

    fn add_node(&mut self, root: &Path) {
        let package = read(root, "package.json");
        let Ok(package) = serde_json::from_str::<Value>(&package) else { return };
        let manager = [
            ("pnpm-lock.yaml", "pnpm"),
            ("yarn.lock", "yarn"),
            ("bun.lock", "bun"),
            ("bun.lockb", "bun"),
        ]
        .into_iter()
        .find_map(|(file, name)| has(root, file).then_some(name))
        .unwrap_or("npm");
        // Test runners that watch the files stop at the end when CI is set.
        let first = |names: &[&str]| {
            let script = names.iter().find(|name| {
                let script = package["scripts"][**name].as_str();
                script.is_some_and(|script| !script.contains(NO_TESTS))
            })?;
            Some(format!("CI=true {manager} run {script}"))
        };
        self.unit.extend(first(&["test:unit", "test"]));
        self.integration.extend(first(&["test:integration"]));
        self.e2e.extend(first(&["test:e2e", "e2e"]));
        self.scan.extend(first(&["lint"]));
        self.scan.extend(first(&["typecheck"]));
    }

    fn add_python(&mut self, root: &Path) {
        let config = read(root, "pyproject.toml");
        let listed = [config.as_str(), &read(root, "requirements.txt")].concat();
        if has(root, "pytest.ini") || listed.contains("pytest") {
            self.unit.push("python3 -m pytest".to_owned());
        }
        if has(root, "ruff.toml") || config.contains("[tool.ruff") {
            self.scan.push("ruff check .".to_owned());
        }
    }

    fn add_go(&mut self, root: &Path) {
        if has(root, "go.mod") {
            self.unit.push("go test ./...".to_owned());
            self.scan.push("go vet ./...".to_owned());
        }
    }

    fn add_java(&mut self, root: &Path) {
        let own = |wrapper: &str, installed: &str| {
            if has(root, wrapper) { format!("./{wrapper}") } else { installed.to_owned() }
        };
        if has(root, "pom.xml") {
            self.unit.push(format!("{} --batch-mode test", own("mvnw", "mvn")));
        } else if has(root, "build.gradle") || has(root, "build.gradle.kts") {
            self.unit.push(format!("{} test", own("gradlew", "gradle")));
        }
    }

    fn add_dotnet(&mut self, root: &Path) {
        let solution = std::fs::read_dir(root).into_iter().flatten().flatten().any(|entry| {
            entry.path().extension().is_some_and(|kind| kind == "sln" || kind == "slnx")
        });
        if solution {
            self.unit.push("dotnet test".to_owned());
        }
    }
}

fn has(root: &Path, file: &str) -> bool {
    root.join(file).is_file()
}

fn read(root: &Path, file: &str) -> String {
    std::fs::read_to_string(root.join(file)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commands(files: &[(&str, &str)]) -> ReviewCommands {
        let dir = tempfile::tempdir().expect("temp");
        for (name, body) in files {
            std::fs::write(dir.path().join(name), body).expect("write");
        }
        ReviewCommands::of(dir.path())
    }

    #[test]
    fn a_project_is_checked_with_its_own_scripts() {
        let scripts = r#"{"scripts":{"test":"vitest","e2e":"playwright test","lint":"biome"}}"#;
        let found = commands(&[("package.json", scripts), ("pnpm-lock.yaml", "")]);
        assert_eq!(found.tests(TestLevel::Unit), ["CI=true pnpm run test"]);
        assert!(found.tests(TestLevel::Integration).is_empty());
        assert_eq!(found.tests(TestLevel::E2e), ["CI=true pnpm run e2e"]);
        assert_eq!(found.scan(), ["CI=true pnpm run lint"]);
    }

    #[test]
    fn a_project_with_two_stacks_is_checked_in_both() {
        let none = r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#;
        let found = commands(&[("Cargo.toml", ""), ("package.json", none), ("pom.xml", "")]);
        let unit = ["cargo test --workspace", "mvn --batch-mode test"];
        assert_eq!(found.tests(TestLevel::Unit), unit);
    }

    #[test]
    fn a_project_without_a_known_stack_has_no_command() {
        assert_eq!(commands(&[("README.md", "")]), ReviewCommands::default());
    }
}
