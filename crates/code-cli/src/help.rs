//! Command line of `cs`, with its help and its refusals in the language of the person.

use std::ffi::OsString;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgAction, Command, CommandFactory, FromArgMatches};

use crate::commands::Cli;
use crate::texts::help;

/// Reads the command, or answers with the help or with what is wrong, and ends the process.
pub fn parse() -> Cli {
    let parsed = translated(Cli::command(), "")
        .try_get_matches_from(with_help_word(std::env::args_os().collect()))
        .and_then(|matches| Cli::from_arg_matches(&matches));
    let refusal = match parsed {
        Ok(cli) => return cli,
        Err(refusal) => refusal,
    };
    match refusal.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            print!("{}", shown(&refusal));
            std::process::exit(0);
        }
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => eprint!("{}", shown(&refusal)),
        _ => eprintln!("{}", explained(&refusal)),
    }
    std::process::exit(refusal.exit_code());
}

/// `cs help board add` asks the same as `cs board add --help`.
fn with_help_word(mut words: Vec<OsString>) -> Vec<OsString> {
    if words.get(1).is_some_and(|word| word == "help") {
        words.remove(1);
        words.push("--help".into());
    }
    words
}

fn text(key: &str) -> &'static str {
    help(key).unwrap_or_default()
}

/// Key of the text of an argument: its own, or the one of every argument with its name.
fn argument_key(path: &str, id: &str) -> String {
    let own = format!("argument.{path}.{id}");
    if help(&own).is_some() { own } else { format!("argument.{id}") }
}

fn translated(command: Command, path: &str) -> Command {
    let about = if path.is_empty() { "about".to_owned() } else { format!("command.{path}") };
    let children: Vec<String> =
        command.get_subcommands().map(|child| child.get_name().to_owned()).collect();
    let mut command = command
        .about(text(&about))
        .disable_help_flag(true)
        .disable_help_subcommand(true)
        .disable_version_flag(true)
        .mut_args(|argument| described(argument, path))
        .subcommand_help_heading(text("word.commands"))
        .subcommand_value_name(text("word.command"))
        .help_template(format!("{{about}}\n\n{}: {{usage}}\n\n{{all-args}}\n", text("word.usage")))
        .arg(asking("help", 'h', ArgAction::Help));
    if path.is_empty() {
        command = command.arg(asking("version", 'V', ArgAction::Version));
    }
    for child in children {
        let inner = if path.is_empty() { child.clone() } else { format!("{path}.{child}") };
        command = command.mut_subcommand(child, |found| translated(found, &inner));
    }
    command
}

fn asking(name: &'static str, short: char, action: ArgAction) -> Arg {
    let argument = Arg::new(name).short(short).long(name).action(action);
    described(argument, "")
}

fn described(argument: Arg, path: &str) -> Arg {
    let mut told = text(&argument_key(path, argument.get_id().as_str())).to_owned();
    let heading = if argument.is_positional() { "word.arguments" } else { "word.options" };
    let default = argument.get_default_values().first().and_then(|value| value.to_str());
    let default = default.filter(|_| argument.get_action().takes_values()).map(str::to_owned);
    let argument = argument.help_heading(text(heading));
    let Some(default) = default else { return argument.help(told) };
    if !default.is_empty() {
        told = format!("{told} [{}: {default}]", text("word.default"));
    }
    argument.help(told).hide_default_value(true)
}

/// `[OPTIONS]` is the only word that the library writes by itself.
fn shown(answer: &clap::Error) -> String {
    let options = format!("[{}]", text("word.options").to_uppercase());
    answer.render().to_string().replace("[OPTIONS]", &options)
}

fn explained(refusal: &clap::Error) -> String {
    let named = |kind| match refusal.get(kind) {
        Some(ContextValue::String(name)) => Some(name.clone()),
        Some(ContextValue::Strings(names)) => Some(names.join(", ")),
        _ => None,
    };
    let argument = named(ContextKind::InvalidArg);
    let (key, subject) = match refusal.kind() {
        ErrorKind::InvalidSubcommand => {
            ("refusal.unknown_command", named(ContextKind::InvalidSubcommand))
        }
        ErrorKind::UnknownArgument => ("refusal.unknown_argument", argument),
        ErrorKind::MissingRequiredArgument => ("refusal.missing_argument", argument),
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => ("refusal.invalid_value", argument),
        _ => ("refusal.other", argument),
    };
    let message = text(key).replace("{{subject}}", &subject.unwrap_or_default());
    format!("{message}\n{}", text("refusal.see_help"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use clap::{Command, CommandFactory};

    use super::{Cli, argument_key, explained, shown, translated, with_help_word};
    use crate::texts::help_catalogs;

    fn keys(command: &Command, path: &str, found: &mut BTreeSet<String>) {
        found.extend(
            command.get_arguments().map(|argument| argument_key(path, argument.get_id().as_str())),
        );
        for child in command.get_subcommands() {
            let inner = format!("{path}.{}", child.get_name());
            let inner = inner.trim_start_matches('.');
            found.insert(format!("command.{inner}"));
            keys(child, inner, found);
        }
    }

    #[test]
    fn every_command_and_argument_is_explained_in_every_language_and_nothing_is_left_over() {
        let mut used = BTreeSet::from(["argument.help", "argument.version"].map(str::to_owned));
        keys(&Cli::command(), "", &mut used);
        for catalog in help_catalogs() {
            let texts = catalog
                .keys()
                .filter(|key| ["command.", "argument."].iter().any(|kind| key.starts_with(kind)));
            assert_eq!(texts.cloned().collect::<BTreeSet<_>>(), used);
            assert_eq!(
                catalog.keys().collect::<Vec<_>>(),
                help_catalogs()[0].keys().collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn the_command_line_is_well_formed() {
        translated(Cli::command(), "").debug_assert();
    }

    fn refusal(words: &[&str]) -> clap::Error {
        let words = with_help_word(words.iter().map(Into::into).collect());
        translated(Cli::command(), "").try_get_matches_from(words).expect_err("refusal")
    }

    #[test]
    fn a_wrong_command_is_explained_by_its_name() {
        assert!(explained(&refusal(&["cs", "fly"])).contains("fly"));
        assert!(explained(&refusal(&["cs", "doctor", "--fly"])).contains("--fly"));
        assert!(explained(&refusal(&["cs", "board", "add"])).contains("<PROJECT_ID>"));
    }

    #[test]
    fn the_word_help_asks_for_the_help_of_a_command() {
        let asked = shown(&refusal(&["cs", "help", "board", "add"]));
        assert_eq!(asked, shown(&refusal(&["cs", "board", "add", "--help"])));
        assert!(asked.contains("cs board add"), "{asked}");
    }
}
