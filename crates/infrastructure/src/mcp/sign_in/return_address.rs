//! [`ReturnAddress`].

use application::shared::ports::PortError;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const PATH: &str = "/api/mcp/oauth/callback";

/// Fixed, because services compare it with the one an app was registered with.
const DEFAULT_PORT: u16 = 47318;
const PORT_VARIABLE: &str = "CODE_STUDIO_OAUTH_PORT";

const MAX_REQUEST: usize = 16 * 1024;

/// Address on this machine the browser comes back to.
#[derive(Debug, Clone, Copy)]
pub struct ReturnAddress {
    port: u16,
}

impl ReturnAddress {
    pub fn from_environment() -> Self {
        let port = std::env::var(PORT_VARIABLE).ok().and_then(|raw| raw.parse().ok());
        Self { port: port.filter(|port| *port != 0).unwrap_or(DEFAULT_PORT) }
    }

    #[cfg(test)]
    pub const fn at(port: u16) -> Self {
        Self { port }
    }

    pub fn url(self) -> String {
        format!("http://127.0.0.1:{}{PATH}", self.port)
    }

    pub async fn listen(self) -> Result<TcpListener, PortError> {
        TcpListener::bind(("127.0.0.1", self.port)).await.map_err(|_| PortError::Refused {
            code: "mcp.return_port_busy",
            subject: self.port.to_string(),
        })
    }
}

/// Query of a request to the return address; `None` for anything else.
pub async fn query(stream: &mut TcpStream) -> Option<String> {
    let mut request = Vec::new();
    let mut chunk = [0; 2048];
    while !request.windows(4).any(|end| end == b"\r\n\r\n") {
        let read = stream.read(&mut chunk).await.ok()?;
        if read == 0 || request.len() > MAX_REQUEST {
            return None;
        }
        request.extend_from_slice(&chunk[..read]);
    }
    let text = String::from_utf8_lossy(&request);
    let target = text.lines().next()?.strip_prefix("GET ")?.split(' ').next()?;
    let (path, query) = target.split_once('?')?;
    (path == PATH).then(|| query.to_owned())
}

pub async fn reply(stream: &mut TcpStream, answer: &str) {
    // The browser may be gone already; the sign-in does not depend on this page.
    let _ = stream.write_all(answer.as_bytes()).await;
    let _ = stream.shutdown().await;
}
