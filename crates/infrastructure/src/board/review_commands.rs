//! [`review_commands`].

use std::path::{Path, PathBuf};

use domain::TestLevel;
use serde_json::Value;

use crate::project::project_parts;

/// What `npm init` writes when a project has no tests.
const NO_TESTS: &str = "no test specified";
/// Lock files, and the program that writes each one.
const MANAGERS: [(&str, &str); 4] =
    [("pnpm-lock.yaml", "pnpm"), ("yarn.lock", "yarn"), ("bun.lock", "bun"), ("bun.lockb", "bun")];

/// What a command looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CommandKind {
    Tests(TestLevel),
    Lint,
    Types,
}

/// Tool that a part of a project is written with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stack {
    Rust,
    Node,
    Python,
    Go,
    Java,
    Dotnet,
}

/// A command that checks a project, and the folder where it runs.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ReviewCommand {
    pub(super) kind: CommandKind,
    pub(super) folder: PathBuf,
    pub(super) line: String,
    stack: Stack,
}

impl ReviewCommand {
    /// Whether it already looks at another folder with the same stack, as a workspace does.
    fn covers(&self, other: &Self) -> bool {
        // `./...` stops where another module of Go begins.
        self.stack != Stack::Go
            && (self.stack, self.kind) == (other.stack, other.kind)
            && other.folder.starts_with(&self.folder)
    }
}

/// Commands of a project, from the files at its root and in the folders of its apps. One of the
/// root comes before the same one of an app.
pub(super) fn review_commands(root: &Path) -> Vec<ReviewCommand> {
    let mut commands: Vec<ReviewCommand> = Vec::new();
    for folder in project_parts(root) {
        let mut found = Found { folder, commands: Vec::new() };
        found.add_rust();
        found.add_node(root);
        found.add_python();
        found.add_go();
        found.add_java();
        found.add_dotnet();
        let new = found.commands.into_iter();
        let new: Vec<_> = new.filter(|own| !commands.iter().any(|old| old.covers(own))).collect();
        commands.extend(new);
    }
    commands
}

struct Found {
    folder: PathBuf,
    commands: Vec<ReviewCommand>,
}

impl Found {
    fn add(&mut self, stack: Stack, kind: CommandKind, line: impl Into<String>) {
        let (folder, line) = (self.folder.clone(), line.into());
        self.commands.push(ReviewCommand { kind, folder, line, stack });
    }

    fn add_rust(&mut self) {
        if self.has("Cargo.toml") {
            self.add(Stack::Rust, CommandKind::Tests(TestLevel::Unit), "cargo test --workspace");
            let lint = "cargo clippy --workspace --all-targets -- -D warnings";
            self.add(Stack::Rust, CommandKind::Lint, lint);
        }
    }

    fn add_node(&mut self, root: &Path) {
        let Ok(package) = serde_json::from_str::<Value>(&self.read("package.json")) else { return };
        // An app of a workspace has its lock file at the root.
        let manager = self
            .folder
            .ancestors()
            .take_while(|own| own.starts_with(root))
            .find_map(|own| {
                MANAGERS.iter().find_map(|(file, name)| own.join(file).is_file().then_some(*name))
            })
            .unwrap_or("npm");
        for (kind, names) in [
            (CommandKind::Tests(TestLevel::Unit), ["test:unit", "test"].as_slice()),
            (CommandKind::Tests(TestLevel::Integration), &["test:integration"]),
            (CommandKind::Tests(TestLevel::E2e), &["test:e2e", "e2e"]),
            (CommandKind::Lint, &["lint"]),
            (CommandKind::Types, &["typecheck"]),
        ] {
            let script = names.iter().find(|name| {
                let script = package["scripts"][**name].as_str();
                script.is_some_and(|script| !script.contains(NO_TESTS))
            });
            if let Some(script) = script {
                // Test runners that watch the files stop at the end when CI is set.
                self.add(Stack::Node, kind, format!("CI=true {manager} run {script}"));
            }
        }
    }

    fn add_python(&mut self) {
        let config = self.read("pyproject.toml");
        let listed = [config.as_str(), &self.read("requirements.txt")].concat();
        if self.has("pytest.ini") || listed.contains("pytest") {
            self.add(Stack::Python, CommandKind::Tests(TestLevel::Unit), "python3 -m pytest");
        }
        if self.has("ruff.toml") || config.contains("[tool.ruff") {
            self.add(Stack::Python, CommandKind::Lint, "ruff check .");
        }
    }

    fn add_go(&mut self) {
        if self.has("go.mod") {
            self.add(Stack::Go, CommandKind::Tests(TestLevel::Unit), "go test ./...");
            self.add(Stack::Go, CommandKind::Lint, "go vet ./...");
        }
    }

    fn add_java(&mut self) {
        let own = |wrapper: &str, installed: &str| {
            if self.has(wrapper) { format!("./{wrapper}") } else { installed.to_owned() }
        };
        let line = if self.has("pom.xml") {
            format!("{} --batch-mode test", own("mvnw", "mvn"))
        } else if self.has("build.gradle") || self.has("build.gradle.kts") {
            format!("{} test", own("gradlew", "gradle"))
        } else {
            return;
        };
        self.add(Stack::Java, CommandKind::Tests(TestLevel::Unit), line);
    }

    fn add_dotnet(&mut self) {
        let solution = std::fs::read_dir(&self.folder).into_iter().flatten().flatten();
        let mut solution = solution.map(|entry| entry.path());
        if solution.any(|own| own.extension().is_some_and(|kind| kind == "sln" || kind == "slnx")) {
            self.add(Stack::Dotnet, CommandKind::Tests(TestLevel::Unit), "dotnet test");
        }
    }

    fn has(&self, file: &str) -> bool {
        self.folder.join(file).is_file()
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.folder.join(file)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNIT: CommandKind = CommandKind::Tests(TestLevel::Unit);
    const TESTED: &str = r#"{"scripts":{"test":"vitest"}}"#;

    /// The folder and the line of each command of a kind.
    fn commands(kind: CommandKind, files: &[(&str, &str)]) -> Vec<(String, String)> {
        let dir = tempfile::tempdir().expect("temp");
        for (name, body) in files {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            std::fs::write(path, body).expect("write");
        }
        let all = review_commands(dir.path()).into_iter().filter(|own| own.kind == kind);
        let folder = |own: &ReviewCommand| {
            own.folder.strip_prefix(dir.path()).expect("inside").to_string_lossy().into_owned()
        };
        all.map(|own| (folder(&own), own.line)).collect()
    }

    fn told(commands: &[(String, String)]) -> Vec<(&str, &str)> {
        commands.iter().map(|(folder, line)| (folder.as_str(), line.as_str())).collect()
    }

    #[test]
    fn a_project_is_checked_with_its_own_scripts() {
        let scripts = r#"{"scripts":{"test":"vitest","e2e":"playwright test","lint":"biome"}}"#;
        let files = [("package.json", scripts), ("pnpm-lock.yaml", "")];
        assert_eq!(told(&commands(UNIT, &files)), [("", "CI=true pnpm run test")]);
        assert!(commands(CommandKind::Tests(TestLevel::Integration), &files).is_empty());
        let e2e = commands(CommandKind::Tests(TestLevel::E2e), &files);
        assert_eq!(told(&e2e), [("", "CI=true pnpm run e2e")]);
        assert_eq!(told(&commands(CommandKind::Lint, &files)), [("", "CI=true pnpm run lint")]);
        assert!(commands(CommandKind::Types, &files).is_empty());
    }

    #[test]
    fn a_project_with_two_stacks_is_checked_in_both() {
        let none = r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#;
        let found = commands(UNIT, &[("Cargo.toml", ""), ("package.json", none), ("pom.xml", "")]);
        let expected = [("", "cargo test --workspace"), ("", "mvn --batch-mode test")];
        assert_eq!(told(&found), expected);
        assert!(commands(UNIT, &[("README.md", "")]).is_empty());
    }

    #[test]
    fn each_app_is_checked_in_its_folder() {
        let found = commands(
            UNIT,
            &[
                ("package.json", "{}"),
                ("yarn.lock", ""),
                ("apps/web/package.json", TESTED),
                ("apps/web/node_modules/left/package.json", TESTED),
                ("services/api/pom.xml", ""),
                ("services/api/mvnw", ""),
            ],
        );
        let expected =
            [("apps/web", "CI=true yarn run test"), ("services/api", "./mvnw --batch-mode test")];
        assert_eq!(told(&found), expected);
    }

    #[test]
    fn what_the_root_checks_is_not_checked_again() {
        let found = commands(
            UNIT,
            &[
                ("package.json", TESTED),
                ("apps/web/package.json", TESTED),
                ("Cargo.toml", ""),
                ("crates/domain/Cargo.toml", ""),
                ("go.mod", ""),
                ("tools/go.mod", ""),
            ],
        );
        let expected = [
            ("", "cargo test --workspace"),
            ("", "CI=true npm run test"),
            ("", "go test ./..."),
            ("tools", "go test ./..."),
        ];
        assert_eq!(told(&found), expected);
    }
}
