//! [`ServiceSubjectModel`].

use std::error::Error as _;
use std::time::Duration;

use application::knowledge::ports::{ReadFor, SubjectTexts};
use application::shared::ports::PortError;
use domain::SubjectReader;
use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use tracing::warn;

const KEY_REFUSED: &str = "knowledge.key_refused";
const AT_LIMIT: &str = "knowledge.reader_limit";
const UNREACHABLE: &str = "knowledge.reader_unreachable";
const REFUSED: &str = "knowledge.reader_refused";

const LIMIT: Duration = Duration::from_secs(30);
/// Enough to tell subjects apart, and a third of the space of the whole.
const NUMBERS: usize = 512;

/// Reads subjects with a service, that gets the texts and a key of the person.
pub struct ServiceSubjectModel {
    client: Client,
    openai: String,
    voyage: String,
}

#[derive(Deserialize)]
struct Answer {
    data: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    index: usize,
    embedding: Vec<f32>,
}

fn body(reader: SubjectReader, texts: &[String], read_for: ReadFor) -> Value {
    if reader == SubjectReader::Voyage {
        let kind = match read_for {
            ReadFor::Keeping => "document",
            ReadFor::Searching => "query",
        };
        return json!({
            "model": "voyage-4-lite", "input": texts, "input_type": kind,
            "output_dimension": NUMBERS
        });
    }
    json!({ "model": "text-embedding-3-small", "input": texts, "dimensions": NUMBERS })
}

impl ServiceSubjectModel {
    /// Uses the public addresses of the services.
    pub fn new() -> Result<Self, PortError> {
        Self::at("https://api.openai.com", "https://api.voyageai.com")
    }

    fn at(openai: &str, voyage: &str) -> Result<Self, PortError> {
        // Following a redirect would send the key wherever the answer says.
        let client = Client::builder()
            .timeout(LIMIT)
            .redirect(Policy::none())
            .user_agent("code-studio")
            .build()
            .map_err(|error| PortError::Io(error.to_string()))?;
        Ok(Self { client, openai: openai.to_owned(), voyage: voyage.to_owned() })
    }

    pub(super) async fn read(&self, asked: SubjectTexts) -> Result<Vec<Vec<f32>>, PortError> {
        let SubjectTexts { reader, key, texts, read_for } = asked;
        let refused = |code| PortError::Refused { code, subject: reader.service().to_owned() };
        let unreachable = |error: reqwest::Error| {
            let cause = error.source().map(ToString::to_string).unwrap_or_default();
            warn!(service = reader.service(), cause, "the service cannot be reached");
            refused(UNREACHABLE)
        };
        let mut key = HeaderValue::from_str(&format!("Bearer {}", key.unwrap_or_default()))
            .map_err(|_| refused(KEY_REFUSED))?;
        key.set_sensitive(true);
        let place = if reader == SubjectReader::Voyage { &self.voyage } else { &self.openai };
        let request = self.client.post(format!("{place}/v1/embeddings"));
        let request = request.header(AUTHORIZATION, key).json(&body(reader, &texts, read_for));
        let answer = request.send().await.map_err(unreachable)?;
        match answer.status() {
            own if own.is_success() => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(refused(KEY_REFUSED));
            }
            // Also when the account has no credit.
            StatusCode::TOO_MANY_REQUESTS | StatusCode::PAYMENT_REQUIRED => {
                return Err(refused(AT_LIMIT));
            }
            status => {
                warn!(service = reader.service(), %status, "the service refused");
                return Err(refused(REFUSED));
            }
        }
        let mut answer: Answer = answer.json().await.map_err(|_| refused(REFUSED))?;
        answer.data.sort_by_key(|own| own.index);
        Ok(answer.data.into_iter().map(|own| with_length_one(own.embedding)).collect())
    }
}

fn with_length_one(mut numbers: Vec<f32>) -> Vec<f32> {
    let length = numbers.iter().map(|own| own * own).sum::<f32>().sqrt().max(f32::MIN_POSITIVE);
    for own in &mut numbers {
        *own /= length;
    }
    numbers
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// Answers once, and gives back what it was asked.
    async fn server(
        status: &'static str,
        content: &'static str,
    ) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let place = format!("http://{}", listener.local_addr().expect("address"));
        let asked = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut asked = String::new();
            let mut part = vec![0; 4096];
            while !asked.contains('}') {
                let count = stream.read(&mut part).await.expect("read");
                asked.push_str(&String::from_utf8_lossy(&part[..count]));
            }
            let head = format!("HTTP/1.1 {status}\r\ncontent-length: {}\r\n\r\n", content.len());
            stream.write_all(format!("{head}{content}").as_bytes()).await.expect("write");
            asked
        });
        (place, asked)
    }

    fn texts(reader: SubjectReader) -> SubjectTexts {
        let texts = vec!["one".to_owned(), "two".to_owned()];
        SubjectTexts { reader, key: Some("k-1".to_owned()), texts, read_for: ReadFor::Searching }
    }

    #[tokio::test]
    async fn the_answers_come_in_the_order_of_the_texts() {
        let content = r#"{"data":[{"index":1,"embedding":[0,2]},{"index":0,"embedding":[3,4]}]}"#;
        let (place, asked) = server("200 OK", content).await;
        let model = ServiceSubjectModel::at("http://127.0.0.1:1", &place).expect("model");
        let read = model.read(texts(SubjectReader::Voyage)).await.expect("read");
        assert_eq!(read, [vec![0.6, 0.8], vec![0.0, 1.0]]);
        let asked = asked.await.expect("asked");
        assert!(asked.starts_with("POST /v1/embeddings"), "{asked}");
        assert!(asked.to_lowercase().contains("authorization: bearer k-1"), "{asked}");
        assert!(asked.contains(r#""input_type":"query""#), "{asked}");
    }

    #[tokio::test]
    async fn each_refusal_has_its_code() {
        for (status, code) in [
            ("401 Unauthorized", "knowledge.key_refused"),
            ("429 Too Many Requests", "knowledge.reader_limit"),
            ("302 Found", "knowledge.reader_refused"),
        ] {
            let (place, _asked) = server(status, "{}").await;
            let model = ServiceSubjectModel::at(&place, "").expect("model");
            let error = model.read(texts(SubjectReader::OpenAi)).await.expect_err(status);
            assert!(
                matches!(error, PortError::Refused { code: own, .. } if own == code),
                "{error}"
            );
        }
    }
}
