//! Attach mode: a running RustySplash server reached over loopback HTTP.

mod request;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::future::BoxFuture;
use tokio::time::Instant;

use crate::discovery::Record;
use crate::error::Error;
use crate::home::blocking;
use crate::observation::AttachWitness;
use crate::splash::Backend;
use crate::sse::{ErrorEnvelope, Parser};
use crate::status::{LifecycleState, Status};
use crate::stream::{ChatStream, EventSender};
use crate::types::{ChatRequest, EngineMode, Event};

/// Limit for connection setup and for each complete control request.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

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
            .retry(reqwest::retry::never())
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
            .timeout(CONNECT_TIMEOUT)
            .send()
            .await
            .map_err(|error| transport_error("asking the server whether it is ready", &error))?;
        let ready = match response.status() {
            reqwest::StatusCode::OK => true,
            reqwest::StatusCode::SERVICE_UNAVAILABLE => false,
            _ => return Err(remote_error(response, None).await),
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
async fn remote_error(response: reqwest::Response, witness: Option<&dyn AttachWitness>) -> Error {
    let status = response.status().as_u16();
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u32>().ok());
    let envelope = response.bytes().await.ok().and_then(|body| {
        if let Some(witness) = witness {
            witness.error_body(false, &body);
        }
        serde_json::from_slice::<ErrorEnvelope>(&body).ok()
    });
    match envelope {
        Some(envelope) => envelope.error.into_error(status, retry_after),
        None => Error::Remote {
            status,
            kind: None,
            code: "http_error".to_owned(),
            message: format!("the server answered status {status}"),
        },
    }
}

/// Reads the response body and sends its events on until the reply ends, the
/// deadline passes or the consumer is gone. Returning drops the response,
/// which closes the connection; the server takes that as a cancellation.
async fn pump(mut response: reqwest::Response, sender: EventSender, mut parser: Parser) {
    loop {
        // `closed` holds no data. On cancellation any half-read chunk is
        // dropped with the response it belongs to.
        let chunk = tokio::select! {
            biased;
            () = sender.closed() => return,
            chunk = response.chunk() => chunk,
        };
        let failure = match chunk {
            Ok(Some(bytes)) => {
                // Finishing a call can parse its entire argument object.
                // Only the decoder and this chunk can outlive cancellation.
                let decoded = blocking(move || {
                    let items = parser.feed(&bytes);
                    (parser, items)
                })
                .await;
                let (next, items) = match decoded {
                    Ok(batch) => batch,
                    Err(error) => {
                        drop(response);
                        let _ = sender.send(Err(error)).await;
                        return;
                    }
                };
                parser = next;
                for item in items {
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
        drop(response);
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
        mut request: ChatRequest,
        deadline: Instant,
    ) -> BoxFuture<'_, Result<ChatStream, Error>> {
        Box::pin(async move {
            let explicit_stop = !request.stop.is_empty();
            let witness = request.hooks.attach_witness.take();
            let model = self.model_id.clone();
            let body = blocking(move || request::encode(request, model)).await??;
            if Instant::now() >= deadline {
                return Err(crate::stream::deadline_error());
            }
            let pending = self
                .client
                .post(self.url("/v1/chat/completions"))
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body);
            let response = pending
                .send()
                .await
                .map_err(|error| transport_error("sending the chat request", &error))?;
            if let Some(witness) = &witness {
                let retry_after: Vec<_> = response
                    .headers()
                    .get_all(reqwest::header::RETRY_AFTER)
                    .iter()
                    .map(|value| value.as_bytes())
                    .collect();
                witness.response(response.status().as_u16(), &retry_after);
            }
            if !response.status().is_success() {
                return Err(remote_error(response, witness.as_deref()).await);
            }
            Ok(ChatStream::spawn(deadline, |sender| {
                pump(response, sender, Parser::live(explicit_stop, witness))
            }))
        })
    }

    fn status(&self) -> BoxFuture<'_, Result<Status, Error>> {
        Box::pin(async move {
            let response = self
                .client
                .get(self.url("/status"))
                .timeout(CONNECT_TIMEOUT)
                .send()
                .await
                .map_err(|error| transport_error("asking the server for its status", &error))?;
            if !response.status().is_success() {
                return Err(remote_error(response, None).await);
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
