//! [`HttpMcpRegistry`].

use std::time::Duration;

use application::mcp::ports::{McpRegistry, McpRegistryPage};
use application::shared::ports::PortError;
use async_trait::async_trait;
use reqwest::{Client, Url};
use serde_json::Value;
use tracing::warn;

use super::published_server::read_server;

const OFFICIAL: &str = "https://registry.modelcontextprotocol.io";
const LIMIT: Duration = Duration::from_secs(15);
const PAGE: &str = "30";
/// Anybody writes in the registry, so an answer is not taken whatever its size.
const MAX_BYTES: usize = 4 * 1024 * 1024;
const UNREACHABLE: &str = "mcp.registry_unreachable";

/// Asks the registry through its public API, version 0.1.
pub struct HttpMcpRegistry {
    client: Client,
    address: String,
}

impl HttpMcpRegistry {
    /// The official registry.
    pub fn official() -> Result<Self, PortError> {
        Self::at(OFFICIAL)
    }

    fn at(address: &str) -> Result<Self, PortError> {
        let client = Client::builder().timeout(LIMIT).user_agent("code-studio").build();
        let client = client.map_err(|error| PortError::Io(error.to_string()))?;
        Ok(Self { client, address: address.to_owned() })
    }

    async fn read(&self, address: Url) -> Result<Value, String> {
        let answer = self.client.get(address).send().await.map_err(|e| e.to_string())?;
        let mut answer = answer.error_for_status().map_err(|e| e.to_string())?;
        let mut body = Vec::new();
        while let Some(part) = answer.chunk().await.map_err(|e| e.to_string())? {
            body.extend_from_slice(&part);
            if body.len() > MAX_BYTES {
                return Err("the answer is too long".to_owned());
            }
        }
        serde_json::from_slice(&body).map_err(|e| e.to_string())
    }
}

#[async_trait]
impl McpRegistry for HttpMcpRegistry {
    async fn search(&self, text: &str, from: Option<&str>) -> Result<McpRegistryPage, PortError> {
        let refused = |error: String| {
            warn!(%error, "the MCP registry did not answer");
            PortError::Refused { code: UNREACHABLE, subject: String::new() }
        };
        let mut query = vec![("search", text), ("limit", PAGE), ("version", "latest")];
        query.extend(from.map(|cursor| ("cursor", cursor)));
        let address = Url::parse_with_params(&format!("{}/v0.1/servers", self.address), &query)
            .map_err(|error| refused(error.to_string()))?;
        let page = self.read(address).await.map_err(refused)?;
        let found = page["servers"].as_array().ok_or_else(|| refused("no servers".to_owned()))?;
        let next = page["metadata"]["nextCursor"].as_str().filter(|next| !next.is_empty());
        Ok(McpRegistryPage {
            servers: found.iter().filter_map(read_server).collect(),
            next: next.map(str::to_owned),
        })
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::{HttpMcpRegistry, McpRegistry};

    async fn answering(answer: String) -> (HttpMcpRegistry, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        let asked = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = vec![0; 4096];
            let read = stream.read(&mut request).await.expect("read");
            stream.write_all(answer.as_bytes()).await.expect("write");
            String::from_utf8_lossy(&request[..read]).into_owned()
        });
        (HttpMcpRegistry::at(&address).expect("client"), asked)
    }

    fn ok(body: &str) -> String {
        let length = body.len();
        format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}")
    }

    #[tokio::test]
    async fn a_search_asks_for_the_newest_and_reads_what_it_can() {
        let body = r#"{"servers":[
            {"server":{"name":"io.github.a/one","description":"d","version":"1.0"},"_meta":{}},
            {"odd":true}
        ],"metadata":{"nextCursor":"next one"}}"#;
        let (registry, asked) = answering(ok(body)).await;
        let page = registry.search("a&b", Some("from here")).await.expect("page");
        assert_eq!((page.servers.len(), page.next.as_deref()), (1, Some("next one")));
        let asked = asked.await.expect("asked");
        let wanted = "/v0.1/servers?search=a%26b&limit=30&version=latest&cursor=from+here ";
        assert!(asked.contains(wanted), "{asked}");
    }

    #[tokio::test]
    async fn a_registry_that_does_not_answer_well_is_told_by_its_code() {
        for answer in ["HTTP/1.1 503 X\r\ncontent-length: 0\r\n\r\n".to_owned(), ok("[]")] {
            let (registry, _asked) = answering(answer).await;
            let error = registry.search("ab", None).await.expect_err("refused");
            assert_eq!(error.message().0, "mcp.registry_unreachable");
        }
    }
}
