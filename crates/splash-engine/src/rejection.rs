//! Private comparison against the original request error on the child pipe.

use std::fmt;
use std::time::Instant;

use splash_protocol::{FailureClass, Frame};

/// A trusted local callback for a single submission. It runs on the supervisor
/// before error mapping and must be bounded, nonblocking and panic-free. Drop
/// the comparison when the requester finishes, including on cancellation.
pub type RejectionSink = Box<dyn FnOnce(NativeRejection) + Send>;

/// A single-use comparison with a native request error. The original frame is
/// private and never goes through the general frame observer. Keep this value
/// in memory only until the corresponding requester has received its result.
pub struct NativeRejection {
    engine_pid: u32,
    request_id: u64,
    read_at: Instant,
    frame: Frame,
}

impl NativeRejection {
    pub(crate) fn new(engine_pid: u32, request_id: u64, read_at: Instant, frame: Frame) -> Self {
        Self { engine_pid, request_id, read_at, frame }
    }

    /// PID of the child whose stdout supplied the frame.
    #[must_use]
    pub fn engine_pid(&self) -> u32 {
        self.engine_pid
    }

    /// Native request ID used to select the owning route.
    #[must_use]
    pub fn request_id(&self) -> u64 {
        self.request_id
    }

    /// Monotonic time when the reader assembled the complete frame.
    #[must_use]
    pub fn read_at(&self) -> Instant {
        self.read_at
    }

    /// Compare the independently identified child and request with the fields
    /// received by the requester. Supply zero for an inapplicable delay after
    /// checking its absence on the wire. Consumes the private frame.
    #[must_use]
    pub fn matches(
        self,
        engine_pid: u32,
        request_id: u64,
        code: &str,
        message: &str,
        retryable: bool,
        retry_after_seconds: u32,
    ) -> bool {
        if self.engine_pid != engine_pid || self.request_id != request_id {
            return false;
        }
        let (Ok(code_len), Ok(message_len)) = (u32::try_from(code.len()), u32::try_from(message.len()))
        else {
            return false;
        };
        // Protocol.cpp encodeError (v20). Compare the original bytes because
        // the ordinary decoder replaces invalid UTF-8. Only capacity.limit
        // and capacity.fitsTokens are outside the requester comparison.
        const CAPACITY_BYTES: usize = size_of::<u8>() + size_of::<u32>();
        self.frame.payload
            .strip_prefix(&[FailureClass::RequestError.to_wire(), u8::from(retryable)])
            .and_then(|rest| rest.strip_prefix(&retry_after_seconds.to_le_bytes()))
            .and_then(|rest| rest.strip_prefix(&request_id.to_le_bytes()))
            .and_then(|rest| rest.get(CAPACITY_BYTES..))
            .and_then(|rest| rest.strip_prefix(&code_len.to_le_bytes()))
            .and_then(|rest| rest.strip_prefix(&message_len.to_le_bytes()))
            .and_then(|rest| rest.strip_prefix(code.as_bytes()))
            == Some(message.as_bytes())
    }
}

impl fmt::Debug for NativeRejection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("NativeRejection")
            .field("engine_pid", &self.engine_pid)
            .field("request_id", &self.request_id)
            .field("read_at", &self.read_at)
            .finish_non_exhaustive()
    }
}
