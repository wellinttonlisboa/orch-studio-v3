//! Name to show for a program that works in a terminal.

/// Programs that only run another one.
const RUNNERS: [&str; 9] =
    ["node", "bun", "deno", "python", "python3", "ruby", "sh", "bash", "zsh"];

/// Short name of a command line, such as `pnpm dev` for `node /opt/bin/pnpm dev --port 80`. What
/// may hold a password, as an address or a value, is left out.
pub(super) fn program_label(command_line: &str) -> String {
    let mut words = command_line.split_whitespace();
    let mut program = words.next().map(name_of).unwrap_or_default();
    let mut words = words.peekable();
    if RUNNERS.contains(&program.as_str())
        && let Some(script) = words.next_if(|word| !word.starts_with('-') && word.contains('/'))
    {
        let name = name_of(script);
        program = name.split('.').next().unwrap_or(&name).into();
    }
    let plain = |word: &&str| word.chars().all(|own| own.is_alphanumeric() || "-_.".contains(own));
    match words.next().filter(|word| !word.starts_with('-')).filter(plain) {
        Some(word) => format!("{program} {word}"),
        None => program,
    }
}

/// Last part of a path. A login shell is called `-zsh`.
fn name_of(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.trim_start_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::program_label;

    #[test]
    fn it_names_the_program_that_the_person_ran() {
        for (command_line, label) in [
            ("node /opt/homebrew/bin/pnpm dev --port 80", "pnpm dev"),
            ("/usr/bin/vim", "vim"),
            ("cargo test -p domain", "cargo test"),
            ("sleep 30", "sleep 30"),
            ("node /srv/app/server.js", "server"),
            ("node", "node"),
            ("-zsh", "zsh"),
            ("", ""),
        ] {
            assert_eq!(program_label(command_line), label, "{command_line}");
        }
    }

    #[test]
    fn it_does_not_show_what_may_be_a_password() {
        assert_eq!(program_label("psql postgres://me:secret@host/db"), "psql");
        assert_eq!(program_label("mysql -psecret"), "mysql");
        assert_eq!(program_label("env TOKEN=secret make"), "env");
    }
}
