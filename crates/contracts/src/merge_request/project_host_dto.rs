use application::merge_request::use_cases::{ProjectHostView, SignIn};
use serde::{Deserialize, Serialize};
use specta::Type;

/// The server of a project, and how this computer enters there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ProjectHostDto {
    /// Address of the server.
    pub address: String,
    /// Its name.
    pub host: String,
    /// Whether what is sent there is encrypted.
    pub encrypted: bool,
    /// Groups and name of the project there.
    pub path: String,
    /// Name of the remote of Git.
    pub remote: String,
    /// `cli`, `key`, or `missing`.
    pub sign_in: String,
    /// Who entered.
    pub person: Option<String>,
    /// Code of why the server did not take the key.
    pub problem: Option<String>,
    /// Name that the message of that code mentions.
    pub problem_subject: Option<String>,
    /// Whether the command line of the server is on this computer.
    pub has_cli: bool,
}

/// Gives the key of the person.
#[derive(Clone, Deserialize, Type)]
pub struct SaveHostKeyBody {
    /// Address of the server that the person saw.
    pub address: String,
    /// The key.
    pub key: String,
}

impl From<ProjectHostView> for ProjectHostDto {
    fn from(own: ProjectHostView) -> Self {
        let (sign_in, person, problem) = match own.sign_in {
            SignIn::Cli(person) => ("cli", Some(person.username), None),
            SignIn::Key(Ok(person)) => ("key", Some(person.username), None),
            SignIn::Key(Err(error)) => {
                let (code, subject) = error.message();
                ("key", None, Some((code.to_owned(), subject.to_owned())))
            }
            SignIn::Missing => ("missing", None, None),
        };
        let (problem, problem_subject) = problem.unzip();
        let hosted = own.repository.hosted;
        Self {
            address: hosted.host.to_string(),
            host: hosted.host.name().to_owned(),
            encrypted: hosted.host.is_encrypted(),
            path: hosted.path,
            remote: own.repository.remote,
            sign_in: sign_in.to_owned(),
            person,
            problem,
            problem_subject,
            has_cli: own.has_cli,
        }
    }
}
