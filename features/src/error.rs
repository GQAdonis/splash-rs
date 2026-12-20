//! Why a piece of scenario support failed.

use std::io;
use std::path::PathBuf;

/// A failure of the scenario support code. Messages carry paths, process
/// ids, counts and state names only.
#[derive(Debug, thiserror::Error)]
pub enum SupportError {
    /// A file could not be read.
    #[error("cannot read {}: {source}", .path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why reading failed.
        source: io::Error,
    },
    /// A file or directory could not be written.
    #[error("cannot write {}: {source}", .path.display())]
    Write {
        /// The file or directory.
        path: PathBuf,
        /// Why writing failed.
        source: io::Error,
    },
    /// A line of the golden fixture is not a name and hexadecimal bytes.
    #[error("golden fixture line {line}: {reason}")]
    Fixture {
        /// The line, counted from one.
        line: usize,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// A file the scenarios need is not where it was looked for.
    #[error("BLOCKED: {what} was not found at {}", .path.display())]
    MissingFixture {
        /// What the file is.
        what: &'static str,
        /// Where it was looked for.
        path: PathBuf,
    },
    /// A precondition outside the product is not met.
    #[error("BLOCKED: {reason}")]
    Blocked {
        /// What is missing.
        reason: String,
    },
    /// A system command could not be run.
    #[error("cannot run {program}: {source}")]
    Command {
        /// The command.
        program: &'static str,
        /// Why it could not be run.
        source: io::Error,
    },
    /// A system command ran and failed.
    #[error("{program} ended with {status} and {stderr_bytes} bytes on its standard error")]
    CommandFailed {
        /// The command.
        program: &'static str,
        /// Its exit status.
        status: String,
        /// How much it wrote to standard error.
        stderr_bytes: usize,
    },
    /// A process the scenario drives could not be started.
    #[error("cannot start {}: {source}", .program.display())]
    Spawn {
        /// The executable.
        program: PathBuf,
        /// Why it could not be started.
        source: io::Error,
    },
    /// A started process came without its process id or its pipes.
    #[error("{process} was started without the process id or the pipes the scenario needs")]
    Pipes {
        /// The process.
        process: &'static str,
    },
    /// A process ended before it did what the scenario waited for.
    #[error("{process} ended before {expected}: {status}")]
    Exited {
        /// The process.
        process: &'static str,
        /// What was waited for.
        expected: String,
        /// Its exit status.
        status: String,
    },
    /// A process did not do what the scenario waited for in time.
    #[error("{process} had not {expected} after {seconds} s")]
    TimedOut {
        /// The process.
        process: &'static str,
        /// What was waited for.
        expected: String,
        /// How long the scenario waited.
        seconds: u64,
    },
    /// A process wrote a line that is not the JSON the scenario reads.
    #[error("{process} wrote a line of {bytes} bytes that is not the expected JSON")]
    Line {
        /// The process.
        process: &'static str,
        /// The line's size.
        bytes: usize,
    },
    /// The host program could not start its library handle.
    #[error("the host program could not start RustySplash: {code}")]
    HostStart {
        /// The library's error code.
        code: String,
    },
    /// An HTTP request could not be made.
    #[error("HTTP {action} failed: {message}")]
    Http {
        /// What was being done.
        action: &'static str,
        /// The client's description.
        message: String,
    },
    /// A signal could not be sent.
    #[error("sending {signal} to process {pid} failed: {reason}")]
    Signal {
        /// The process.
        pid: u32,
        /// The signal's name.
        signal: &'static str,
        /// Why sending failed.
        reason: String,
    },
}
