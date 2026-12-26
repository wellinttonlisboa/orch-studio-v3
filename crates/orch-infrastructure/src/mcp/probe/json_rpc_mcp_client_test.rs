//! Tests for [`super::JsonRpcMcpClient`] against small real servers.

use orch_application::mcp::ports::McpProbePort;
use orch_domain::{McpProbeFailure, McpProbeResult, McpToolAccess, McpToolSummary, McpTransport};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::JsonRpcMcpClient;

async fn probe(transport: McpTransport) -> McpProbeResult {
    JsonRpcMcpClient.probe(&transport).await.expect("probe")
}

/// Answers each connection with the next response, whatever it asks.
async fn remote(responses: Vec<String>) -> McpTransport {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}/mcp", listener.local_addr().expect("address"));
    tokio::spawn(async move {
        for response in responses {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = vec![0; 8192];
            let _ = stream.read(&mut request).await.expect("read");
            stream.write_all(response.as_bytes()).await.expect("write");
        }
    });
    McpTransport::Http { url, headers: vec![] }
}

fn answer(head: &str, body: &str) -> String {
    format!("HTTP/1.1 {head}\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len())
}

#[tokio::test]
async fn reads_every_page_from_json_and_from_event_streams() {
    let transport = remote(vec![
        answer("200 OK\r\nmcp-session-id: s1", r#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
        answer("202 Accepted", ""),
        answer(
            "200 OK\r\ncontent-type: text/event-stream",
            concat!(
                "event: message\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/x\"}\n\n",
                "data: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"nextCursor\":\"b\",\"tools\":[",
                "{\"name\":\"get_issue\"},{\"name\":\"bad,Bash\"}]}}\n\n"
            ),
        ),
        answer(
            "200 OK",
            r#"{"jsonrpc":"2.0","id":3,"result":{"tools":[{"name":"get_all","annotations":{"readOnlyHint":false}}]}}"#,
        ),
    ])
    .await;
    let result = probe(transport).await;
    let tools: Vec<_> = result.tools().iter().map(|tool| (tool.name(), tool.access())).collect();
    assert_eq!(tools, [("get_issue", McpToolAccess::Read), ("get_all", McpToolAccess::Write)]);
}

#[tokio::test]
async fn tells_a_missing_sign_in_from_a_refusal() {
    for (head, body, failure) in [
        ("401 Unauthorized", "", McpProbeFailure::NeedsSignIn),
        ("403 Forbidden", "", McpProbeFailure::Rejected),
        ("302 Found\r\nlocation: https://elsewhere.example", "", McpProbeFailure::Rejected),
        ("200 OK", "<html>", McpProbeFailure::InvalidReply),
        (
            "200 OK",
            r#"{"jsonrpc":"2.0","id":1,"error":{"message":"no"}}"#,
            McpProbeFailure::Rejected,
        ),
    ] {
        let result = probe(remote(vec![answer(head, body)]).await).await;
        assert_eq!(result.failure_kind(), Some(failure), "{head}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn talks_to_a_local_program_that_also_prints_notices() {
    let script = r#"echo starting
read a; echo '{"jsonrpc":"2.0","id":1,"result":{}}'
read b; read c; echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[{\"name\":\"$NAME\"}]}}""#;
    let transport = |command: &str| McpTransport::Stdio {
        command: command.to_owned(),
        args: vec!["-c".to_owned(), script.to_owned()],
        env: vec!["NAME=list_files".to_owned()],
    };
    let result = probe(transport("sh")).await;
    assert_eq!(result.tools().first().map(McpToolSummary::name), Some("list_files"), "{result:?}");
    let missing = probe(transport("orch-no-such-program")).await;
    assert_eq!(missing.failure_kind(), Some(McpProbeFailure::CommandNotFound));
    let ends = McpTransport::Stdio { command: "true".to_owned(), args: vec![], env: vec![] };
    assert_eq!(probe(ends).await.failure_kind(), Some(McpProbeFailure::Unreachable));
}
