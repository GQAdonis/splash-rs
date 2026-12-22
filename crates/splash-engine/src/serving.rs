//! One engine's time between Ready and its end: the pending requests, the
//! status requests awaiting an answer, the frames waiting to be written and
//! the liveness probe.

use std::collections::{HashMap, VecDeque};
use std::num::NonZeroUsize;
use std::sync::Arc;

use splash_protocol::{
    DoneEvent, ErrorEvent, Event, FailureClass, Frame, MaskRequestEvent, PixelsRequestEvent,
    StatusJsonEvent, encode_cancel,
    encode_release_request, encode_status_request, encode_stop,
};
use tokio::sync::{mpsc, oneshot};
use tokio::task::{JoinError, JoinSet};
use tokio::time::Instant;

use crate::budgets::{END_ACKNOWLEDGEMENT, LIVENESS_INTERVAL, STATUS_ANSWER};
use crate::error::EngineError;
use crate::masks::{self, Answer, Geometry, Masks};
use crate::observation::Outbound;
use crate::pixels::Pixels;
use crate::rejection::NativeRejection;
use crate::request::{Completion, GenerationOptions, GenerationRequest, RequestEvent};
use crate::routes::Route;
use crate::state::EngineStatus;
use crate::stream::{self, Control, RequestStream};

/// External calls cannot fill more than this many outbound slots. Internal
/// traffic can also queue a probe, one mask reply, one batch of pixel
/// prefixes and one end per active route.
const OUTBOX_LIMIT: usize = 256;

/// Why the engine must be replaced; a description without content.
pub(crate) type Fatal = String;

/// What the handle asks of an engine that serves.
pub(crate) enum Call {
    /// Start a request.
    Submit {
        request: Box<(GenerationRequest, GenerationOptions)>,
        /// When the caller submitted it; the deadline counts from here.
        received_at: Instant,
        reply: oneshot::Sender<Result<RequestStream, EngineError>>,
    },
    /// Ask for the status document.
    Status {
        reply: oneshot::Sender<Result<EngineStatus, EngineError>>,
    },
    /// Ask the engine to release its weights.
    Release {
        reply: oneshot::Sender<Result<(), EngineError>>,
    },
}

impl Call {
    /// Answers the call with `error`. A caller that stopped waiting is ignored.
    pub(crate) fn refuse(self, error: EngineError) {
        match self {
            Self::Submit { reply, .. } => drop(reply.send(Err(error))),
            Self::Status { reply } => drop(reply.send(Err(error))),
            Self::Release { reply } => drop(reply.send(Err(error))),
        }
    }
}

/// The ids the supervisor hands out. They count from 1 for its whole life and
/// are never reused, across relaunches too.
#[derive(Debug)]
pub(crate) struct Ids {
    next_request: u64,
    next_correlation: u64,
}

impl Ids {
    pub(crate) fn new() -> Self {
        Self {
            next_request: 1,
            next_correlation: 1,
        }
    }

    fn request(&mut self) -> u64 {
        let id = self.next_request;
        self.next_request += 1;
        id
    }

    fn correlation(&mut self) -> u64 {
        let id = self.next_correlation;
        self.next_correlation += 1;
        id
    }

    /// Whether a correlation id was ever handed out.
    fn issued_correlation(&self, id: u64) -> bool {
        id != 0 && id < self.next_correlation
    }
}

/// Who waits for a StatusJson.
enum Waiting {
    Status(oneshot::Sender<Result<EngineStatus, EngineError>>),
    Release(oneshot::Sender<Result<(), EngineError>>),
    /// The supervisor's own liveness probe.
    Probe,
}

struct StatusWaiter {
    waiting: Waiting,
    /// When the engine must have answered.
    deadline: Instant,
}

/// The state of one serving engine.
pub(crate) struct Serving {
    engine_pid: u32,
    pending_limit: NonZeroUsize,
    routes: HashMap<u64, Route>,
    waiters: HashMap<u64, StatusWaiter>,
    outbox: VecDeque<Outbound>,
    geometry: Geometry,
    vision: bool,
    /// When the next liveness probe is sent; unset while none is owed or one
    /// is unanswered.
    next_probe_at: Option<Instant>,
    probe_unanswered: bool,
}

impl Serving {
    pub(crate) fn new(
        engine_pid: u32,
        pending_limit: NonZeroUsize,
        geometry: Geometry,
        vision: bool,
    ) -> Self {
        Self {
            engine_pid,
            pending_limit,
            geometry,
            vision,
            routes: HashMap::new(),
            waiters: HashMap::new(),
            outbox: VecDeque::new(),
            next_probe_at: None,
            probe_unanswered: false,
        }
    }

    /// Handles one call from the handle.
    pub(crate) fn on_call(
        &mut self,
        call: Call,
        ids: &mut Ids,
        controls: &mpsc::UnboundedSender<Control>,
    ) {
        // Status and release share their own waiter budget even when the
        // writer drains quickly but no answers arrive. A liveness probe is
        // internal and never consumes an external waiter's slot.
        let waiter_limit = OUTBOX_LIMIT + usize::from(self.probe_unanswered);
        if self.outbox.len() >= OUTBOX_LIMIT
            || (matches!(call, Call::Status { .. } | Call::Release { .. })
                && self.waiters.len() >= waiter_limit)
        {
            call.refuse(EngineError::Busy);
            return;
        }
        let now = Instant::now();
        match call {
            Call::Submit {
                request,
                received_at,
                reply,
            } => {
                let result = self.submit(*request, received_at, now, ids, controls);
                // If the caller stopped waiting, the stream is dropped here and
                // its drop cancels the request.
                drop(reply.send(result));
            }
            Call::Status { reply } => self.ask(Waiting::Status(reply), now, ids),
            Call::Release { reply } => self.ask(Waiting::Release(reply), now, ids),
        }
    }

    fn submit(
        &mut self,
        (request, mut options): (GenerationRequest, GenerationOptions),
        received_at: Instant,
        now: Instant,
        ids: &mut Ids,
        controls: &mpsc::UnboundedSender<Control>,
    ) -> Result<RequestStream, EngineError> {
        // A cancelled generation still occupies its route until the engine
        // acknowledges it. The supervisor alone admits and removes routes.
        if self.routes.len() >= self.pending_limit.get() {
            return Err(EngineError::Busy);
        }
        if !options.images.is_empty() && !self.vision {
            return Err(EngineError::request(
                "invalid_request",
                "the engine does not support image input",
                false,
            ));
        }
        let deadline = received_at.checked_add(request.deadline);
        let request_id = ids.request();
        let prompt_tokens = request.prompt_tokens.len();
        let max_output_tokens = request.max_output_tokens;
        let frame = request.into_frame(request_id, received_at, now, &mut options)?;
        let masks = options.masks.map(Masks::new);
        let mut cancel_work = masks.as_ref().map(|masks| Arc::clone(&masks.cancelled));
        let pixels = if options.images.is_empty() {
            None
        } else {
            let cancelled = Arc::clone(cancel_work.get_or_insert_default());
            Some(Pixels::new(options.images, cancelled, deadline, &options.retention))
        };
        let (producer, stream) = stream::channel(request_id, controls.clone(), cancel_work);
        let mut outbound = Outbound::new(frame, options.observer.clone());
        outbound._retention = options.retention.clone();
        self.outbox.push_back(outbound);
        self.routes.insert(
            request_id,
            Route::new(
                producer,
                prompt_tokens,
                max_output_tokens,
                masks,
                pixels,
                (options.observer, options.rejection),
                options.retention,
            ),
        );
        if self.next_probe_at.is_none() && !self.probe_unanswered {
            self.next_probe_at = Some(now + LIVENESS_INTERVAL);
        }
        tracing::debug!(
            request_id,
            prompt_tokens,
            max_output_tokens,
            pending = self.routes.len(),
            "request submitted"
        );
        Ok(stream)
    }

    /// Queues a StatusRequest, or a ReleaseRequest for a release.
    fn ask(&mut self, waiting: Waiting, now: Instant, ids: &mut Ids) {
        let correlation_id = ids.correlation();
        let frame = match waiting {
            Waiting::Release(_) => encode_release_request(correlation_id),
            Waiting::Status(_) | Waiting::Probe => encode_status_request(correlation_id),
        };
        self.outbox.push_back(Outbound::new(frame, None));
        self.waiters.insert(
            correlation_id,
            StatusWaiter {
                waiting,
                deadline: now + STATUS_ANSWER,
            },
        );
    }

    /// Sends Cancel or Stop for a request that is still pending. A request
    /// that already ended, or whose end was already asked for, is left alone.
    pub(crate) fn end(&mut self, control: Control) {
        let (request_id, encoded) = match control {
            Control::Cancel(request_id) => (request_id, encode_cancel(request_id)),
            Control::Stop(request_id) => (request_id, encode_stop(request_id)),
        };
        let Some(route) = self.routes.get_mut(&request_id) else {
            return;
        };
        // Request ids are never zero, so the encoders do not fail here.
        let Ok(frame) = encoded else {
            return;
        };
        if route.request_end(Instant::now()) {
            self.outbox.push_back(Outbound::new(frame, route.observer.clone()));
            tracing::debug!(request_id, "request end sent");
        }
    }

    /// Whether a frame waits for the writer.
    pub(crate) fn has_outbound(&self) -> bool {
        !self.outbox.is_empty()
    }

    /// The next frame for the writer.
    pub(crate) fn pop_outbound(&mut self) -> Option<Outbound> {
        self.outbox.pop_front()
    }

    /// Routes one engine event. An error means the engine must be replaced.
    pub(crate) fn on_event(
        &mut self,
        (event, frame, at): (Event, Frame, Instant),
        ids: &Ids,
        workers: &mut JoinSet<Answer>,
    ) -> Result<(), Fatal> {
        if !matches!(event, Event::Error(_))
            && let Some(id) = event.request_id()
            && let Some(observer) = self.routes.get(&id).and_then(|route| route.observer.as_ref())
        {
            observer.observe(frame.frame_type, &frame.payload, at.into_std());
        }
        match event {
            Event::Start(start) => self
                .route(start.request_id)?
                .on_start(start.matched_prompt_tokens)
                .map_err(str::to_owned),
            Event::Tokens(tokens) => self
                .route(tokens.request_id)?
                .on_tokens(tokens)
                .map_err(str::to_owned),
            Event::Done(done) => self.on_done(&done),
            Event::Error(error) => self.on_error(error, frame, at),
            Event::StatusJson(status) => self.on_status(&status, ids),
            Event::Warming(_) => Err("a Warming frame arrived after Ready".to_owned()),
            Event::Ready(_) => Err("a second Ready frame arrived".to_owned()),
            Event::StartFailed(_) => Err("a StartFailed frame arrived after Ready".to_owned()),
            Event::PromptProgress(_) => Err("prompt progress arrived unasked".to_owned()),
            Event::MaskRequest(request) => self.request_mask(request, at, workers),
            Event::PixelsRequest(request) => self.request_pixels(request),
        }
    }

    fn route(&mut self, request_id: u64) -> Result<&mut Route, Fatal> {
        self.routes
            .get_mut(&request_id)
            .ok_or_else(|| unknown_request(request_id))
    }

    fn request_pixels(&mut self, request: PixelsRequestEvent) -> Result<(), Fatal> {
        let id = request.request_id;
        let route = self.route(id)?;
        if route.end_deadline().is_some() {
            return Ok(());
        }
        // As in the native client, an engine asking for a nonexistent image
        // has broken the protocol. Failures preparing an actual reply remain
        // local to its request.
        let pixels = route.pixels.as_ref().filter(|pixels| pixels.covers(&request))
            .ok_or_else(|| "the engine requested a missing image span".to_owned())?;
        match pixels.replies(request, &route.observer) {
            Ok(frames) => self.outbox.extend(frames),
            Err(error) => self.provider_failed(id, error),
        }
        Ok(())
    }

    fn request_mask(
        &mut self,
        request: MaskRequestEvent,
        received: Instant,
        workers: &mut JoinSet<Answer>,
    ) -> Result<(), Fatal> {
        let id = request.request_id;
        let geometry = self.geometry;
        let limit = self.pending_limit.get();
        let route = self.route(id)?;
        if route.end_deadline().is_some() {
            return Ok(());
        }
        let masks = route.masks.as_mut().ok_or_else(|| {
            "a mask was requested for an unconstrained request".to_owned()
        })?;
        if let Err(error) = masks.start(request, received, geometry, workers, limit, &route.retention) {
            self.provider_failed(id, error);
        }
        Ok(())
    }

    /// No work crosses routes or engine generations. IDs are never recycled,
    /// and a cancelled or ended route can no longer accept a completed job.
    pub(crate) fn mask_ready(&mut self, result: Result<Answer, JoinError>) {
        let answer = match result {
            Ok(answer) => answer,
            Err(error) => {
                if let Some((&id, _)) = self.routes.iter().find(|(_, route)| {
                    route.masks.as_ref().is_some_and(|masks| masks.owns(&error))
                }) {
                    self.provider_failed(id, masks::unavailable());
                }
                return;
            }
        };
        let id = answer.request_id;
        let Some(route) = self.routes.get_mut(&id) else {
            return;
        };
        let Some(masks) = &mut route.masks else {
            return;
        };
        match masks.accept(answer) {
            Ok(Some(reply)) => {
                // Keep masks in arrival order while giving them priority over
                // long batches of RGB frames with a longer request deadline.
                let frame = Outbound {
                    bytes: reply.bytes,
                    observer: route.observer.clone(),
                    delivery: Some(reply.delivery),
                    pixels: None,
                    _retention: route.retention.clone(),
                };
                if let Some(first_pixel) = self.outbox.iter().position(|item| item.pixels.is_some()) {
                    self.outbox.insert(first_pixel, frame);
                } else {
                    self.outbox.push_back(frame);
                }
            }
            Ok(None) => {}
            Err(error) => self.provider_failed(id, error),
        }
    }

    fn provider_failed(&mut self, id: u64, error: EngineError) {
        if let Some(route) = self.routes.get_mut(&id)
            && route.end_deadline().is_none()
        {
            route.provider_error = Some(error);
            self.end(Control::Cancel(id));
        }
    }

    fn on_done(&mut self, done: &DoneEvent) -> Result<(), Fatal> {
        // Checked while the request is still pending: a Done that breaks a
        // rule fails the engine, and the request then ends with the others.
        self.route(done.request_id)?
            .check_done(done)
            .map_err(str::to_owned)?;
        let route = self
            .routes
            .remove(&done.request_id)
            .ok_or_else(|| unknown_request(done.request_id))?;
        tracing::info!(
            request_id = done.request_id,
            finish = ?done.reason,
            prompt_tokens = done.prompt_tokens,
            completion_tokens = done.completion_tokens,
            prefill_micros = done.prefill_micros,
            decode_micros = done.decode_micros,
            wall_micros = done.wall_micros,
            "request done"
        );
        route.finish(RequestEvent::Done(Completion::from(done)));
        Ok(())
    }

    fn on_error(&mut self, error: ErrorEvent, frame: Frame, at: Instant) -> Result<(), Fatal> {
        if error.failure_class != FailureClass::RequestError {
            return Err(format!("the engine reported {}", error.code));
        }
        let mut route = self
            .routes
            .remove(&error.request_id)
            .ok_or_else(|| unknown_request(error.request_id))?;
        if let Some(compare) = route.rejection.take() {
            compare(NativeRejection::new(self.engine_pid, error.request_id, at.into_std(), frame));
        }
        tracing::info!(
            request_id = error.request_id,
            code = %error.code,
            message_bytes = error.message.len(),
            retryable = error.retryable,
            streamed_tokens = route.streamed(),
            "request failed"
        );
        route.finish(RequestEvent::Failed(EngineError::Request {
            code: error.code,
            message: error.message,
            retryable: error.retryable,
            retry_after_seconds: error.retry_after_seconds,
            fits_tokens: error.fits_tokens,
        }));
        Ok(())
    }

    fn on_status(&mut self, status: &StatusJsonEvent, ids: &Ids) -> Result<(), Fatal> {
        let Some(waiter) = self.waiters.remove(&status.correlation_id) else {
            if ids.issued_correlation(status.correlation_id) {
                return Ok(());
            }
            return Err("a status answer names a correlation id that was never sent".to_owned());
        };
        let document = || {
            status
                .document()
                .map(EngineStatus::new)
                .map_err(|error| EngineError::Protocol {
                    message: error.to_string(),
                })
        };
        match waiter.waiting {
            Waiting::Probe => {
                self.probe_unanswered = false;
                if !self.routes.is_empty() {
                    self.next_probe_at = Some(Instant::now() + LIVENESS_INTERVAL);
                }
            }
            Waiting::Status(reply) => drop(reply.send(document())),
            Waiting::Release(reply) => drop(reply.send(document().and_then(released))),
        }
        Ok(())
    }

    /// The earliest moment a timer must fire, if any.
    pub(crate) fn next_wake(&self) -> Option<Instant> {
        let answers = self.waiters.values().map(|waiter| waiter.deadline);
        let ends = self.routes.values().filter_map(Route::end_deadline);
        let masks = self.routes.values().filter_map(|route| route.masks.as_ref()?.deadline());
        answers.chain(ends).chain(masks).chain(self.next_probe_at).min()
    }

    /// Runs what is due at `now`: an unanswered status request or an
    /// unacknowledged end fails the engine; a due probe is sent.
    pub(crate) fn on_timer(&mut self, now: Instant, ids: &mut Ids) -> Result<(), Fatal> {
        if self.waiters.values().any(|waiter| waiter.deadline <= now) {
            return Err(format!(
                "a status request went unanswered for {} s",
                STATUS_ANSWER.as_secs()
            ));
        }
        let end_overdue = |route: &Route| route.end_deadline().is_some_and(|due| due <= now);
        if self.routes.values().any(end_overdue) {
            return Err(format!(
                "a cancel or stop went unacknowledged for {} s",
                END_ACKNOWLEDGEMENT.as_secs()
            ));
        }
        let expired: Vec<_> = self.routes.iter().filter_map(|(&id, route)| {
            (route.masks.as_ref()?.deadline()? <= now).then_some(id)
        }).collect();
        for id in expired {
            self.provider_failed(id, masks::unavailable());
        }
        if self.next_probe_at.is_some_and(|due| due <= now) {
            self.next_probe_at = None;
            if !self.routes.is_empty() {
                self.probe_unanswered = true;
                self.ask(Waiting::Probe, now, ids);
            }
        }
        Ok(())
    }

    /// Ends every pending request and every waiting status call with `error`,
    /// and drops the frames not yet written.
    pub(crate) fn fail_all(&mut self, error: &EngineError) {
        let pending = self.routes.len();
        for (_, route) in self.routes.drain() {
            route.finish(RequestEvent::Failed(error.clone()));
        }
        for (_, waiter) in self.waiters.drain() {
            match waiter.waiting {
                Waiting::Status(reply) => drop(reply.send(Err(error.clone()))),
                Waiting::Release(reply) => drop(reply.send(Err(error.clone()))),
                Waiting::Probe => {}
            }
        }
        self.outbox.clear();
        self.next_probe_at = None;
        self.probe_unanswered = false;
        if pending != 0 {
            tracing::warn!(pending, error = %error, "pending requests ended");
        }
    }
}

fn unknown_request(request_id: u64) -> Fatal {
    format!("an event names unknown request {request_id}")
}

/// The answer to a ReleaseRequest: the engine gives its weights back only
/// while it holds no request and no restore is under way, and its status
/// document says which.
fn released(status: EngineStatus) -> Result<(), EngineError> {
    if status.weights_released() {
        return Ok(());
    }
    Err(EngineError::request(
        "engine_busy",
        "the engine is serving requests or restoring its weights; it releases them only while idle",
        true,
    ))
}
