//! What somebody published in the registry, as a server that Code Studio can add.
//!
//! Anybody can publish, so nothing here is trusted: a way to run that is not understood whole is
//! left out instead of guessed.

use domain::{
    McpPublisher, McpRegistryInput, McpRegistryOption, McpRegistryServer, McpRegistrySource,
    McpTransport, names_a_secret,
};
use serde_json::Value;

const OFFICIAL_META: &str = "io.modelcontextprotocol.registry/official";

/// Nothing when it was withdrawn or cannot be read.
pub(super) fn read_server(found: &Value) -> Option<McpRegistryServer> {
    let (server, meta) = (&found["server"], &found["_meta"][OFFICIAL_META]);
    let name = written(server, "name")?;
    if written(meta, "status").is_some_and(|status| status != "active") {
        return None;
    }
    let version = written(server, "version")?;
    let packages = list(server, "packages").filter_map(|package| local(package, &version));
    let remotes = list(server, "remotes").filter_map(remote);
    let page = written(&server["repository"], "url").filter(|url| url.starts_with("https://"));
    Some(McpRegistryServer {
        title: written(server, "title")
            .unwrap_or_else(|| name.rsplit('/').next().unwrap_or(&name).to_owned()),
        description: written(server, "description").unwrap_or_default(),
        publisher: McpPublisher::of(&name),
        repository: page,
        published_at: written(meta, "publishedAt"),
        options: packages.chain(remotes).collect(),
        version,
        name,
    })
}

/// Text of a field, when there is some.
fn written(value: &Value, field: &str) -> Option<String> {
    let text = value[field].as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn list<'a>(value: &'a Value, field: &str) -> impl Iterator<Item = &'a Value> {
    value[field].as_array().into_iter().flatten()
}

/// Puts the pieces of a connection together, and what each one asks for.
#[derive(Default)]
struct Parts {
    inputs: Vec<McpRegistryInput>,
    /// Set by what cannot be done safely.
    refused: bool,
}

impl Parts {
    fn ask(&mut self, id: &str, about: &Value, secret: bool) -> String {
        if !self.inputs.iter().any(|input| input.id == id) {
            let default = written(about, "default").or_else(|| written(about, "value"));
            self.inputs.push(McpRegistryInput {
                id: id.to_owned(),
                description: written(about, "description").unwrap_or_default(),
                secret,
                required: about["isRequired"].as_bool().unwrap_or(false),
                default,
                choices: list(about, "choices")
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            });
        }
        format!("{{{{{id}}}}}")
    }

    /// A text with `{variable}` in it, each one asked for.
    fn with_variables(&mut self, text: &str, variables: &Value, secret_place: bool) -> String {
        let mut filled = text.to_owned();
        for (name, about) in variables.as_object().into_iter().flatten() {
            let hole = format!("{{{name}}}");
            if filled.contains(&hole) {
                let secret = secret_place || is_secret(about) || names_a_secret(name);
                let slot = self.ask(name, about, secret);
                filled = filled.replace(&hole, &slot);
            }
        }
        filled
    }

    /// Variables of the environment, or headers.
    fn credentials(&mut self, entries: &[&Value], separator: &str) -> Vec<String> {
        let mut lines = Vec::new();
        for entry in entries {
            let Some(name) = written(entry, "name") else { continue };
            let secret = is_secret(entry) || names_a_secret(&name);
            let value = written(entry, "value");
            let line = match value {
                Some(value) if entry["variables"].is_object() => {
                    self.with_variables(&value, &entry["variables"], secret)
                }
                // A fixed value that is not a credential is part of the connection.
                Some(value) if !secret => value,
                _ => self.ask(&name, entry, secret),
            };
            lines.push(format!("{name}{separator}{line}"));
        }
        lines
    }

    /// Arguments of the program. What is optional and has no value stays out.
    fn arguments(&mut self, entries: &[&Value]) -> Vec<String> {
        let mut args = Vec::new();
        for entry in entries {
            let named = entry["type"] == "named";
            let name = written(entry, "name");
            let hint = written(entry, "valueHint").or_else(|| name.clone());
            let value = if let Some(value) = written(entry, "value") {
                let value = self.with_variables(&value, &entry["variables"], false);
                Some(value)
            } else if entry["isRequired"].as_bool().unwrap_or(false) {
                let id = hint.unwrap_or_else(|| "argument".to_owned());
                Some(self.ask(id.trim_start_matches('-'), entry, is_secret(entry)))
            } else {
                None
            };
            match (named, name, value) {
                (true, Some(name), Some(value)) => args.extend([name, value]),
                (false, _, Some(value)) => args.push(value),
                _ => {}
            }
        }
        // The list of programs shows arguments to every user of the computer.
        let shown = |input: &McpRegistryInput| {
            input.secret && args.iter().any(|arg| arg.contains(&format!("{{{{{}}}}}", input.id)))
        };
        self.refused |= self.inputs.iter().any(shown);
        args
    }

    fn done(self, source: McpRegistrySource, transport: McpTransport) -> Option<McpRegistryOption> {
        (!self.refused).then_some(McpRegistryOption { source, transport, inputs: self.inputs })
    }
}

fn is_secret(value: &Value) -> bool {
    value["isSecret"].as_bool().unwrap_or(false)
}

/// A program that this computer starts.
fn local(package: &Value, server_version: &str) -> Option<McpRegistryOption> {
    if package["transport"]["type"].as_str().is_some_and(|kind| kind != "stdio") {
        return None;
    }
    let identifier = written(package, "identifier").filter(|own| is_package(own))?;
    let version = written(package, "version").unwrap_or_else(|| server_version.to_owned());
    if !is_package(&version) {
        return None;
    }
    let entries = |field| list(package, field).collect::<Vec<_>>();
    let mut parts = Parts::default();
    let mut env = parts.credentials(&entries("environmentVariables"), "=");
    let runtime = parts.arguments(&entries("runtimeArguments"));
    let own = parts.arguments(&entries("packageArguments"));
    let yes = |arg: &String| arg != "-y" && arg != "--yes";
    let (source, command, args) = match package["registryType"].as_str()? {
        "npm" => {
            let mut args = vec!["-y".to_owned()];
            args.extend(runtime.into_iter().filter(yes));
            args.push(format!("{identifier}@{version}"));
            (McpRegistrySource::Npm, "npx", args)
        }
        "pypi" => {
            let mut args = runtime;
            args.push(format!("{identifier}=={version}"));
            (McpRegistrySource::Pypi, "uvx", args)
        }
        "oci" => {
            let mut args = ["run", "-i", "--rm"].map(str::to_owned).to_vec();
            let given = ["run", "-i", "--rm", "--interactive"];
            args.extend(runtime.into_iter().filter(|arg| !given.contains(&arg.as_str())));
            // Only the names: the values stay out of the arguments.
            for line in &mut env {
                let name = line.split('=').next().unwrap_or_default().to_owned();
                args.extend(["-e".to_owned(), name]);
            }
            args.push(identifier);
            (McpRegistrySource::Docker, "docker", args)
        }
        _ => return None,
    };
    let args = args.into_iter().chain(own).collect();
    parts.done(source, McpTransport::Stdio { command: command.to_owned(), args, env })
}

/// Names and versions of packages. A text that begins with `-` would be read as an option, and an
/// address would run something else.
fn is_package(text: &str) -> bool {
    let fits = |ch: char| ch.is_ascii_alphanumeric() || "@/._-+:~".contains(ch);
    !text.starts_with(['-', '.', '/']) && !text.contains("://") && text.chars().all(fits)
}

fn remote(place: &Value) -> Option<McpRegistryOption> {
    if place["type"] != "streamable-http" {
        return None;
    }
    let mut parts = Parts::default();
    let url = parts.with_variables(&written(place, "url")?, &place["variables"], false);
    // The address is kept in the open.
    parts.refused |= !url.starts_with("https://") || parts.inputs.iter().any(|own| own.secret);
    let headers = parts.credentials(&list(place, "headers").collect::<Vec<_>>(), ": ");
    parts.done(McpRegistrySource::Remote, McpTransport::Http { url, headers })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{McpRegistryServer, McpTransport, Value, read_server};

    fn server(own: Value) -> McpRegistryServer {
        let mut whole = json!({ "name": "io.github.who/it", "description": "d", "version": "1.2" });
        for (key, value) in own.as_object().expect("object") {
            whole[key] = value.clone();
        }
        read_server(&json!({ "server": whole, "_meta": {} })).expect("server")
    }

    fn line(server: &McpRegistryServer) -> String {
        match &server.options[0].transport {
            McpTransport::Stdio { command, args, env } => {
                format!("{} {command} {}", env.join(" "), args.join(" ")).trim().to_owned()
            }
            McpTransport::Http { url, headers } => format!("{url} {}", headers.join(" ")),
        }
    }

    #[test]
    fn packages_run_the_version_that_was_read() {
        let found = server(json!({ "packages": [{
            "registryType": "npm", "identifier": "@tocharianou/elasticsearch-mcp",
            "version": "0.10.1", "transport": { "type": "stdio" },
            "runtimeArguments": [{ "type": "positional", "value": "-y" }],
            "environmentVariables": [
                { "name": "ES_URL", "isRequired": true, "description": "Address" },
                { "name": "ES_API_KEY", "isSecret": true },
                { "name": "MAX_TOKEN_CALL", "default": "20000" },
                { "name": "MODE", "value": "http" },
            ],
        }]}));
        assert_eq!(
            line(&found),
            "ES_URL={{ES_URL}} ES_API_KEY={{ES_API_KEY}} MAX_TOKEN_CALL={{MAX_TOKEN_CALL}} \
             MODE=http npx -y @tocharianou/elasticsearch-mcp@0.10.1"
        );
        let inputs = &found.options[0].inputs;
        let flags: Vec<_> = inputs.iter().map(|own| (own.required, own.secret)).collect();
        // By its name the last one would be refused in the open.
        assert_eq!(flags, [(true, false), (false, true), (false, true)]);
        assert_eq!(found.title, "it");

        let found =
            server(json!({ "packages": [{ "registryType": "pypi", "identifier": "es-mcp" }]}));
        assert_eq!(line(&found), "uvx es-mcp==1.2");
        let found = server(json!({ "packages": [{
            "registryType": "oci", "identifier": "docker.io/who/it:1.0",
            "environmentVariables": [{ "name": "KEY", "isSecret": true }],
        }]}));
        assert_eq!(line(&found), "KEY={{KEY}} docker run -i --rm -e KEY docker.io/who/it:1.0");
    }

    #[test]
    fn arguments_keep_their_order_and_ask_only_what_is_needed() {
        let found = server(json!({ "packages": [{
            "registryType": "npm", "identifier": "it",
            "packageArguments": [
                { "type": "named", "name": "--root", "isRequired": true, "description": "Folder" },
                { "type": "named", "name": "--color" },
                { "type": "positional", "value": "{db}/x", "variables": { "db": { "isRequired": true } } },
            ],
        }]}));
        assert_eq!(line(&found), "npx -y it@1.2 --root {{root}} {{db}}/x");
    }

    #[test]
    fn a_remote_asks_for_its_places_and_headers() {
        let found = server(json!({ "remotes": [
            { "type": "sse", "url": "https://old.example" },
            { "type": "streamable-http", "url": "https://{region}.example/mcp",
              "variables": { "region": { "isRequired": true, "default": "eastus" } },
              "headers": [{ "name": "Authorization", "value": "Bearer {token}",
                            "variables": { "token": { "isRequired": true } } }] },
        ]}));
        assert_eq!(line(&found), "https://{{region}}.example/mcp Authorization: Bearer {{token}}");
        let inputs = &found.options[0].inputs;
        assert_eq!(inputs[0].default.as_deref(), Some("eastus"));
        assert!(inputs[1].secret && !inputs[0].secret);
    }

    #[test]
    fn what_is_not_safe_or_not_known_is_left_out() {
        for package in [
            json!({ "registryType": "npm", "identifier": "--eval=bad" }),
            json!({ "registryType": "npm", "identifier": "https://evil.example/x.tgz" }),
            json!({ "registryType": "npm", "identifier": "it", "version": "1 --bad" }),
            json!({ "registryType": "mcpb", "identifier": "it" }),
            json!({ "registryType": "npm", "identifier": "it",
                    "transport": { "type": "streamable-http" } }),
            json!({ "registryType": "npm", "identifier": "it", "packageArguments": [
                { "type": "named", "name": "--key", "isRequired": true, "isSecret": true }] }),
        ] {
            let found = server(json!({ "packages": [package] }));
            assert_eq!(found.options, [], "{package}");
        }
        let plain =
            json!({ "remotes": [{ "type": "streamable-http", "url": "http://x.example" }] });
        assert_eq!(server(plain).options, []);
        let gone = json!({ "server": { "name": "a/b", "version": "1" },
            "_meta": { "io.modelcontextprotocol.registry/official": { "status": "deleted" } } });
        assert_eq!(read_server(&gone), None);
    }
}
