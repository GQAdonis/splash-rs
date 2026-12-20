//! Attach mode: a running RustySplash server reached over loopback HTTP.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::future::BoxFuture;
use serde::Serialize;

use crate::discovery::Record;
use crate::error::Error;
use crate::splash::Backend;
use crate::sse::{ErrorEnvelope, Parser};
use crate::status::{LifecycleState, Status};
use crate::stream::{ChatStream, EventSender};
use crate::types::{ChatRequest, EngineMode, Event};

/// How long a connection to the loopback server may take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// The body of a chat completions request.
#[derive(Serialize)]
struct WireRequest<'a> {
    model: &'a str,
    messages: Vec<WireMessage<'a>>,
    stream: bool,
    stream_options: StreamOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_k: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presence_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<i128>,
}

#[derive(Serialize)]
struct WireMessage<'a> {
    role: &'static str,
    content: &'a str,
}

#[derive(Serialize)]
struct StreamOptions {
    include_usage: bool,
}

impl<'a> WireRequest<'a> {
    fn new(request: &'a ChatRequest, served_model: &'a str) -> Self {
        let sampling = request.sampling;
        Self {
            model: request.model.as_deref().unwrap_or(served_model),
            messages: request
                .messages
                .iter()
                .map(|message| WireMessage {
                    role: message.role.as_str(),
                    content: &message.content,
                })
                .collect(),
            stream: true,
            stream_options: StreamOptions {
                include_usage: true,
            },
            max_completion_tokens: request.max_tokens,
            temperature: sampling.temperature,
            top_p: sampling.top_p,
            top_k: sampling.top_k,
            min_p: sampling.min_p,
            presence_penalty: sampling.presence_penalty,
            frequency_penalty: sampling.frequency_penalty,
            repetition_penalty: sampling.repetition_penalty,
            seed: sampling.seed,
        }
    }
}

/// The server this host is attached to.
pub(crate) struct AttachBackend {
    client: reqwest::Client,
    /// `http://127.0.0.1:port`, with no trailing slash.
    base: String,
    model_id: String,
    /// What the server last said about its readiness.
    ready: AtomicBool,
}

impl AttachBackend {
    /// Connects to the server `record` names and asks whether it is ready.
    pub(crate) async fn connect(record: &Record, record_path: &Path) -> Result<Self, Error> {
        let address = loopback_address(record, record_path)?;
        let client = reqwest::Client::builder()
            .no_proxy()
            // The discovered loopback endpoint is the only permitted recipient,
            // including when a 307 or 308 would replay the request body.
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(CONNECT_TIMEOUT)
            .build()
            .map_err(|_| Error::Start {
                message: "the HTTP client could not be built".to_owned(),
            })?;
        let backend = Self {
            client,
            base: format!("http://{address}"),
            model_id: record.model_id.clone(),
            ready: AtomicBool::new(false),
        };
        let response = backend
            .client
            .get(backend.url("/ready"))
            .send()
            .await
            .map_err(|error| transport_error("asking the server whether it is ready", &error))?;
        let ready = match response.status() {
            reqwest::StatusCode::OK => true,
            reqwest::StatusCode::SERVICE_UNAVAILABLE => false,
            _ => return Err(remote_error(response).await),
        };
        backend.ready.store(ready, Ordering::Relaxed);
        tracing::info!(
            server_pid = record.pid,
            port = address.port(),
            ready,
            "attached to a running server"
        );
        Ok(backend)
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }
}

/// The record's address, which must be a loopback one: an attached host
/// never sends a conversation anywhere else.
fn loopback_address(record: &Record, record_path: &Path) -> Result<SocketAddr, Error> {
    let Some(address) = record.socket_address() else {
        return Err(Error::NoRunningServer {
            record: record_path.to_path_buf(),
        });
    };
    if address.ip().is_loopback() {
        Ok(address)
    } else {
        Err(Error::Start {
            message: format!(
                "the discovery record at {} names an address that is not loopback",
                record_path.display()
            ),
        })
    }
}

/// A failed exchange with the server, without the request it carried.
fn transport_error(action: &str, error: &reqwest::Error) -> Error {
    let kind = if error.is_connect() {
        "the connection failed"
    } else if error.is_timeout() {
        "the server did not answer in time"
    } else if error.is_body() || error.is_decode() {
        "the response could not be read"
    } else {
        "the request failed"
    };
    Error::Io {
        message: format!("{action}: {kind}"),
    }
}

/// The error a response that is not a success describes.
async fn remote_error(response: reqwest::Response) -> Error {
    let status = response.status().as_u16();
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u32>().ok());
    match response.json::<ErrorEnvelope>().await {
        Ok(envelope) => envelope.error.into_error(status, retry_after),
        Err(_) => Error::Remote {
            status,
            code: "http_error".to_owned(),
            message: format!("the server answered status {status}"),
        },
    }
}

fn deadline_error() -> Error {
    Error::EngineRequest {
        code: "deadline_exceeded".to_owned(),
        message: "the deadline passed before the reply ended".to_owned(),
        retryable: false,
        retry_after_seconds: 0,
    }
}

/// Reads the response body and sends its events on until the reply ends, the
/// deadline passes or the consumer is gone. Returning drops the response,
/// which closes the connection; the server takes that as a cancellation.
async fn pump(mut response: reqwest::Response, sender: EventSender, deadline: Duration) {
    let mut parser = Parser::default();
    let expiry = tokio::time::sleep(deadline);
    tokio::pin!(expiry);
    loop {
        // Losing a branch loses nothing: `closed` and the sleep hold no data,
        // and when either wins the task returns, so a half-read chunk is
        // dropped with the response it belongs to.
        let chunk = tokio::select! {
            biased;
            () = sender.closed() => return,
            () = &mut expiry => {
                let _ = sender.send(Err(deadline_error())).await;
                return;
            }
            chunk = response.chunk() => chunk,
        };
        let failure = match chunk {
            Ok(Some(bytes)) => {
                for item in parser.feed(&bytes) {
                    let last = matches!(item, Ok(Event::Done(_)) | Err(_));
                    if sender.send(item).await.is_err() || last {
                        return;
                    }
                }
                continue;
            }
            Ok(None) => Error::Io {
                message: "the server closed the stream before the reply ended".to_owned(),
            },
            Err(error) => transport_error("reading the reply", &error),
        };
        let _ = sender.send(Err(failure)).await;
        return;
    }
}

impl Backend for AttachBackend {
    fn mode(&self) -> EngineMode {
        EngineMode::Attach
    }

    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    fn chat_stream(
        &self,
        request: ChatRequest,
        deadline: Duration,
    ) -> BoxFuture<'_, Result<ChatStream, Error>> {
        Box::pin(async move {
            let pending = self
                .client
                .post(self.url("/v1/chat/completions"))
                .json(&WireRequest::new(&request, &self.model_id));
            let response = pending
                .send()
                .await
                .map_err(|error| transport_error("sending the chat request", &error))?;
            if !response.status().is_success() {
                return Err(remote_error(response).await);
            }
            Ok(ChatStream::spawn(|sender| pump(response, sender, deadline)))
        })
    }

    fn status(&self) -> BoxFuture<'_, Result<Status, Error>> {
        Box::pin(async move {
            let response = self
                .client
                .get(self.url("/status"))
                .send()
                .await
                .map_err(|error| transport_error("asking the server for its status", &error))?;
            if !response.status().is_success() {
                return Err(remote_error(response).await);
            }
            // The status is the server's own, its mode included: this handle's
            // mode is what `Splash::mode` reports.
            let status = response
                .json::<Status>()
                .await
                .map_err(|error| transport_error("reading the server's status", &error))?;
            self.ready
                .store(status.state == LifecycleState::Ready, Ordering::Relaxed);
            Ok(status)
        })
    }

    fn release_memory(&self) -> BoxFuture<'_, Result<(), Error>> {
        Box::pin(async {
            Err(Error::Unsupported {
                field: "release_memory".to_owned(),
            })
        })
    }

    fn publish_address(&self, _address: SocketAddr) -> BoxFuture<'_, Result<(), Error>> {
        Box::pin(async {
            Err(Error::Unsupported {
                field: "publish_address".to_owned(),
            })
        })
    }

    fn shutdown(&self) -> BoxFuture<'_, Result<(), Error>> {
        Box::pin(async move {
            self.ready.store(false, Ordering::Relaxed);
            Ok(())
        })
    }
}
