//! Trusted, in-process observations for the eight Phase 2a cases. One observer
//! per daemon or host lifetime. Keep snapshots local to the comparison, then
//! drop them. No payload-bearing type here implements Debug or Serialize.

mod frames;
mod pattern;

use std::collections::BTreeMap;
use std::io::Read;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock, RwLock, Weak};
use std::time::Instant;

use splash_api::{AdmissionEvent, AdmissionState, ConnectionEvent, GatewayObserver};
use splash_chat::PreparedPrompt;
use splash_core::{
    DocumentWitness, FrameObserver, FrameType, Observation, PatternObserver, PreparedConversation,
    ReasoningEffort, RequestObserver,
};

use super::{Fault, Result};
pub use frames::{Done, Frame, Start};
pub use pattern::{PatternTrace, PatternWitness};

/// Host choices only. Enable masks for the short branch comparisons, since
/// retaining a mask per token across long generations can dwarf the answers.
#[derive(Default)]
pub struct Options {
    pub masks: bool,
    pub counts_only: bool,
    pub patterns: Option<Arc<dyn PatternWitness>>,
}

#[derive(Clone, Copy)]
pub struct Admission {
    pub at: Instant,
    pub connection: Option<u64>,
    pub state: AdmissionState,
}

pub struct Render {
    pub at: Instant,
    pub text: String,
    pub prompt: PreparedPrompt,
    pub thinking: bool,
    pub effort: ReasoningEffort,
    pub thinking_token_budget: Option<u32>,
    pub images: Vec<Image>,
}

pub struct Image {
    pub offset: u32,
    pub tokens: u32,
    pub grid_height: u32,
    pub grid_width: u32,
    pub digest_lo: u64,
    pub digest_hi: u64,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Default)]
pub struct Request {
    pub admission: Vec<Admission>,
    pub core: Vec<(Instant, Observation)>,
    pub frames: Vec<Frame>,
    pub renders: Vec<Arc<Render>>,
    pub decoded: Vec<(u32, Arc<str>)>,
    /// Token position and the two read lengths before channel projection.
    pub close_reads: Vec<(u32, usize, usize)>,
    pub validation_inputs: Vec<(Instant, Arc<str>)>,
    pub validations: Vec<Arc<PatternTrace>>,
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub connections: Vec<ConnectionEvent>,
    pub requests: BTreeMap<Arc<str>, Request>,
}

fn unique<T>(mut items: impl Iterator<Item = T>) -> Result<T> {
    let first = items.next().ok_or(Fault::Blocked("missing observer correlation"))?;
    if items.next().is_some() {
        return Err(Fault::Fail("ambiguous observer correlation"));
    }
    Ok(first)
}

impl Snapshot {
    pub fn request(&self, id: &str) -> Result<&Request> {
        self.requests
            .get(id.strip_prefix("chatcmpl-").unwrap_or(id))
            .ok_or(Fault::Blocked("request not observed"))
    }

    /// Only for serialized requests without a completion ID.
    pub fn request_id_between(&self, started: Instant, headers_at: Instant) -> Result<&str> {
        self.received(|event| (started..=headers_at).contains(&event.at))
    }

    pub fn connection_for(&self, port: u16) -> Result<u64> {
        let mut sequences = self.connections.iter().filter(|event| event.port == port);
        let seq = sequences.next().ok_or(Fault::Blocked("peer not observed"))?.seq;
        if sequences.any(|event| event.seq != seq) {
            return Err(Fault::Blocked("peer port reused"));
        }
        Ok(seq)
    }

    pub fn for_port(&self, port: u16) -> Result<&str> {
        let seq = self.connection_for(port)?;
        self.received(|event| event.connection == Some(seq))
    }

    fn received(&self, selected: impl Fn(&Admission) -> bool) -> Result<&str> {
        let events = self.requests.iter().flat_map(|(id, request)| {
            request.admission.iter().map(move |event| (id.as_ref(), event))
        });
        unique(events.filter_map(|(id, event)| {
            (matches!(event.state, AdmissionState::Received) && selected(event)).then_some(id)
        }))
    }

    pub fn dispatches(&self) -> usize {
        self.requests.values().map(|r| r.count(FrameType::Request)).sum()
    }

    fn push(&mut self, record: Record) {
        let (id, event) = match record {
            Record::Socket(connection) => {
                self.connections.push(connection);
                return;
            }
            Record::For(id, event) => (id, event),
        };
        let request = self.requests.entry(id).or_default();
        match event {
            Event::Admission(entry) => request.admission.push(entry),
            Event::Core(at, entry) => request.core.push((at, entry)),
            Event::Frame(frame) => request.frames.push(frame),
            Event::Render(render) => request.renders.push(render),
            Event::Decoded(position, text, reads) => {
                if let Some((first, second)) = reads {
                    request.close_reads.push((position, first, second));
                }
                request.decoded.push((position, text));
            }
            Event::Answer(at, text) => request.validation_inputs.push((at, text)),
            Event::Validation(trace) => request.validations.push(trace),
        }
    }
}

enum Record {
    Socket(ConnectionEvent),
    For(Arc<str>, Event),
}

enum Event {
    Admission(Admission),
    Core(Instant, Observation),
    Frame(Frame),
    Render(Arc<Render>),
    Decoded(u32, Arc<str>, Option<(usize, usize)>),
    Answer(Instant, Arc<str>),
    Validation(Arc<PatternTrace>),
}

// Bound total sends and retained content over one observer lifetime. A lost
// record blocks comparisons, especially claims of zero dispatch.
const RECORD_LIMIT: usize = 524_288;
const PAYLOAD_LIMIT: usize = 256 * 1024 * 1024;

struct Feed {
    rejection: RwLock<Weak<PrivateRoute>>,
    disclosed: AtomicBool,
    document: OnceLock<(Arc<str>, Mutex<Option<DocumentWitness>>)>,
    settings: Options,
    tx: Sender<Record>,
    records: AtomicUsize,
    bytes: AtomicUsize,
    lost: AtomicBool,
    validation_id: AtomicUsize,
}

impl Feed {
    fn reserve(&self, bytes: usize) -> bool {
        if self.lost.load(Ordering::Acquire) {
            return false;
        }
        if self.bytes.fetch_add(bytes, Ordering::Relaxed).saturating_add(bytes) > PAYLOAD_LIMIT {
            self.lost.store(true, Ordering::Release);
            return false;
        }
        true
    }

    fn send(&self, record: Record) {
        // Sender never waits for the reader. Bound sends before enqueueing
        // instead of preallocating the entire record budget on every launch.
        if self.records.fetch_add(1, Ordering::Relaxed) >= RECORD_LIMIT
            || self.tx.send(record).is_err()
        {
            self.lost.store(true, Ordering::Release);
        }
    }
}

pub struct Observer {
    address: OnceLock<SocketAddr>,
    feed: Arc<Feed>,
    reader: Mutex<(Receiver<Record>, Snapshot)>,
}

// Only the coordinator owns a strong reference across an invocation.
// Drop private comparison data on cancellation. Never send it to a Snapshot.
#[derive(Default)]
pub(super) struct PrivateRoute {
    owner: OnceLock<Arc<str>>,
    native: OnceLock<splash_core::NativeRejection>,
    duplicate: AtomicBool,
}

impl PrivateRoute {
    pub(super) fn finish(self: Arc<Self>, id: &str) -> Result<Option<splash_core::NativeRejection>> {
        let route = Arc::try_unwrap(self).map_err(|_| Fault::Blocked("private callback pending"))?;
        if route.duplicate.load(Ordering::Acquire) {
            return Err(Fault::Fail("multiple private submissions"));
        }
        let owner = route.owner.into_inner().ok_or(Fault::Blocked("missing private route"))?;
        if owner.as_ref() != id {
            return Err(Fault::Fail("private route crossed requests"));
        }
        Ok(route.native.into_inner())
    }
}

impl Observer {
    pub fn new() -> Arc<Self> {
        Self::configured(Options::default())
    }

    pub fn configured(settings: Options) -> Arc<Self> {
        let (tx, rx) = mpsc::channel();
        Arc::new(Self {
            address: OnceLock::new(),
            feed: Arc::new(Feed {
                rejection: RwLock::default(),
                disclosed: AtomicBool::new(false),
                document: OnceLock::new(),
                settings,
                tx,
                records: AtomicUsize::new(0),
                bytes: AtomicUsize::new(0),
                lost: AtomicBool::new(false),
                validation_id: AtomicUsize::new(1),
            }),
            reader: Mutex::new((rx, Snapshot::default())),
        })
    }

    pub fn listening_addr(&self) -> Option<SocketAddr> {
        self.address.get().copied()
    }

    pub(super) fn arm_rejection(&self) -> Result<Arc<PrivateRoute>> {
        let busy = Fault::Blocked("private observation already active");
        let mut slot = self.feed.rejection.try_write().map_err(|_| busy)?;
        if slot.upgrade().is_some() {
            return Err(busy);
        }
        let route = Arc::new(PrivateRoute::default());
        *slot = Arc::downgrade(&route);
        Ok(route)
    }

    /// Only after the selected client's headers have been received. The
    /// client still owns the connection and has not written any body bytes.
    pub fn bind_document(&self, port: u16, id: &str, witness: DocumentWitness) -> Result<()> {
        if self.snapshot()?.for_port(port)? != id {
            return Err(Fault::Blocked("document request correlation lost"));
        }
        self.feed.document.set((Arc::from(id), Mutex::new(Some(witness))))
            .map_err(|_| Fault::Blocked("document witness already assigned"))
    }

    /// Use a fresh synthetic ID for each public library invocation. HTTP
    /// invocations are automatically bound to the gateway's own ID.
    pub fn host(&self, id: &str) -> Arc<dyn RequestObserver> {
        Arc::new(Invocation { id: Arc::from(id), feed: self.feed.clone() })
    }

    /// The scenario coordinator is the sole reader. Poll after synchronizing
    /// with the relevant operation. In-flight snapshots can be incomplete.
    pub fn snapshot(&self) -> Result<Snapshot> {
        if self.feed.disclosed.load(Ordering::Acquire) {
            return Err(Fault::Fail("private error reached general observer"));
        }
        let mut reader = self.reader.try_lock().map_err(|_| Fault::Blocked("observer reader busy"))?;
        let (rx, snapshot) = &mut *reader;
        for record in rx.try_iter() {
            snapshot.push(record);
        }
        if self.feed.lost.load(Ordering::Acquire) {
            return Err(Fault::Blocked("observer capacity or delivery lost"));
        }
        Ok(snapshot.clone())
    }

    /// After shutdown compare each reservation to its own release. Concurrent
    /// callbacks can arrive in a different order than changes to global totals.
    pub fn ensure_released(&self) -> Result<()> {
        for request in self.snapshot()?.requests.values() {
            let mut acquired = 0;
            let mut finished = 0;
            let mut reserved = Vec::new();
            let mut retained = Vec::new();
            let mut released = Vec::new();
            for event in &request.admission {
                match event.state {
                    AdmissionState::Acquired { .. } => acquired += 1,
                    AdmissionState::Finished { .. } => finished += 1,
                    AdmissionState::Reserved { bytes, .. } => reserved.push(bytes),
                    AdmissionState::Retained { bytes, .. } => retained.push(bytes),
                    AdmissionState::Released { bytes, .. } => released.push(bytes),
                    _ => {}
                }
            }
            if acquired > 1 || acquired != finished {
                return Err(Fault::Fail("generation slot imbalance"));
            }
            let expected = if retained.is_empty() { &reserved } else { &retained };
            if reserved.len() > acquired || retained.len() > reserved.len() || &released != expected {
                return Err(Fault::Fail("input charge imbalance"));
            }
        }
        Ok(())
    }
}

impl GatewayObserver for Observer {
    fn listening(&self, address: SocketAddr) {
        if self.address.set(address).is_err() {
            self.feed.lost.store(true, Ordering::Release);
        }
    }

    fn connection(&self, event: ConnectionEvent) {
        self.feed.send(Record::Socket(event));
    }

    fn observe(&self, event: AdmissionEvent<'_>) {
        if let Some(witness) = &self.feed.settings.patterns {
            witness.admission(event.id, event.state);
        }
        let entry = Admission { at: event.at, connection: event.connection, state: event.state };
        self.feed.send(Record::For(Arc::from(event.id), Event::Admission(entry)));
    }

    fn request(&self, id: &str) -> Option<Arc<dyn RequestObserver>> {
        Some(self.host(id))
    }
}

#[derive(Clone)]
struct Invocation {
    id: Arc<str>,
    feed: Arc<Feed>,
}

impl Invocation {
    fn send(&self, event: Event) {
        self.feed.send(Record::For(self.id.clone(), event));
    }
}

impl RequestObserver for Invocation {
    fn observe(&self, event: Observation) {
        if let Observation::Validation(validation) = event {
            super::coverage::validation(&self.id, validation);
        }
        if let Some(witness) = &self.feed.settings.patterns {
            witness.core(&self.id, event);
        }
        self.send(Event::Core(Instant::now(), event));
    }

    fn frames(&self) -> Option<Arc<dyn FrameObserver>> {
        Some(Arc::new(self.clone()))
    }

    fn rejections(&self) -> Option<splash_core::RejectionSink> {
        let Ok(slot) = self.feed.rejection.try_read() else {
            self.feed.lost.store(true, Ordering::Release);
            return None;
        };
        let route = slot.upgrade()?;
        if route.owner.set(self.id.clone()).is_err() {
            route.duplicate.store(true, Ordering::Release);
            return None;
        }
        let weak = Arc::downgrade(&route);
        Some(Box::new(move |native| {
            if let Some(route) = weak.upgrade()
                && route.native.set(native).is_err()
            {
                route.duplicate.store(true, Ordering::Release);
            }
        }))
    }

    fn patterns(&self) -> Option<Arc<dyn PatternObserver>> {
        let witness = self.feed.settings.patterns.as_deref()?;
        let validation = self.feed.validation_id.fetch_add(1, Ordering::Relaxed);
        let trace = PatternTrace::new(self.id.clone(), validation, witness);
        self.send(Event::Validation(trace.clone()));
        Some(trace)
    }

    fn documents(&self) -> Option<DocumentWitness> {
        let (id, slot) = self.feed.document.get()?;
        if id != &self.id {
            return None;
        }
        match slot.try_lock() {
            Ok(mut witness) => witness.take(),
            Err(_) => {
                self.feed.lost.store(true, Ordering::Release);
                None
            }
        }
    }

    fn rendered(&self, text: &str, prepared: &PreparedConversation) {
        if self.feed.settings.counts_only {
            return;
        }
        let at = Instant::now();
        let prompt_bytes = std::mem::size_of_val(prepared.prompt.tokens.as_slice());
        let bytes = prepared.images.iter().fold(text.len().saturating_add(prompt_bytes), |n, image| {
            n.saturating_add(image.pixels.len())
        });
        if !self.feed.reserve(bytes) {
            return;
        }
        let images = prepared.images.iter().map(|image| Image {
            offset: image.offset,
            tokens: image.tokens,
            grid_height: image.grid_height,
            grid_width: image.grid_width,
            digest_lo: image.digest_lo,
            digest_hi: image.digest_hi,
            pixels: image.pixels.clone(),
        }).collect();
        self.send(Event::Render(Arc::new(Render {
            at,
            text: text.to_owned(),
            prompt: prepared.prompt.clone(),
            thinking: prepared.thinking,
            effort: prepared.reasoning_effort,
            thinking_token_budget: prepared.thinking_token_budget,
            images,
        })));
    }

    fn decoded(&self, token_position: u32, segment: &str) {
        if !self.feed.settings.counts_only && self.feed.reserve(segment.len()) {
            // THINK-1. Read the actual borrowed decoder output here, while
            // the projector is waiting. The delimiter is one native token.
            let mut input = segment.as_bytes();
            let reads = (input.len() == 8).then(|| {
                let (mut head, mut tail) = ([0; 4], [0; 4]);
                let first = input.read(&mut head).ok()?;
                let second = input.read(&mut tail).ok()?;
                (head == *b"</th" && tail == *b"ink>").then_some((first, second))
            }).flatten();
            self.send(Event::Decoded(token_position, Arc::from(segment), reads));
        }
    }

    fn validation_input(&self, answer: &str) {
        if !self.feed.settings.counts_only && self.feed.reserve(answer.len()) {
            self.send(Event::Answer(Instant::now(), Arc::from(answer)));
        }
    }
}

impl FrameObserver for Invocation {
    fn observe(&self, kind: FrameType, payload: &[u8], at: Instant) {
        if kind == FrameType::Error {
            self.feed.disclosed.store(true, Ordering::Release);
            return;
        }
        let options = &self.feed.settings;
        let mask = matches!(kind, FrameType::MaskResponse | FrameType::MaskRequest);
        let capture = !options.counts_only && (!mask || options.masks);
        if !capture || self.feed.reserve(payload.len()) {
            self.send(Event::Frame(Frame::capture(kind, payload, at, capture)));
        }
    }
}
