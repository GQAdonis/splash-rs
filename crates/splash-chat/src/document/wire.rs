//! Private, single-exchange pipe protocol for rustysplash-document-worker.
//! All integer fields are little-endian. The parent sends no PDF bytes
//! until it has checked the receipt on the child's private stdout.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::time::Duration;

use nix::sys::resource::{Resource, setrlimit};

use super::{DocumentError, Witness};
use crate::MediaEvent;

/// Combined decoded sources and prepared page representations per request.
pub const MAX_PDF_BYTES: usize = 64 * 1024 * 1024;
/// Maximum page count across a request.
pub const MAX_PAGES: usize = 64;
/// Source-text scalar limit per document, before labels and trimming.
pub const MAX_CHARACTERS: usize = 1_000_000;
/// Combined prepared text and image URLs per document.
pub const MAX_RENDERED_BYTES: usize = 32 * 1024 * 1024;
/// Peak supervised worker budget.
pub const MAX_MEMORY_BYTES: usize = 1024 * 1024 * 1024;
/// Maximum size of a rendered page before image preprocessing.
pub const MAX_PAGE_PIXELS: usize = 1024 * 1024;
pub(super) const MAX_OUTPUT: usize = 64 * 1024 * 1024;
pub(super) const PNG_PREFIX: &str = "data:image/png;base64,";
pub(super) const SCRATCH: &str = "/private/tmp/rustysplash-";
const MAGIC: &[u8; 4] = b"RSP2";
// Prefix records on the private stdout pipe. Values 0..=3 terminate
// observations and start the existing single result frame.
const PAGE_COUNT: u8 = 4;
const PAGE_LIMIT: u8 = 5;
const TEXT: u8 = 6;
const RASTER: u8 = 7;

/// Parent-supplied ceilings, tightened by earlier documents.
pub struct Limits {
    /// Remaining pages.
    pub pages: usize,
    /// Maximum extracted characters.
    pub characters: usize,
    /// Remaining prepared representation bytes.
    pub rendered: usize,
}

/// Unencoded full-page image and corresponding labelled text.
pub struct Page {
    /// Page label, trimmed extracted text and line breaks.
    pub text: String,
    /// Complete PNG file in memory.
    pub png: Vec<u8>,
}

impl Page {
    /// Match the source server's four bytes per character and padded data URL.
    pub fn rendered_bytes(&self) -> usize {
        self.text.chars().count().saturating_mul(4)
            .saturating_add(PNG_PREFIX.len())
            .saturating_add(self.png.len().div_ceil(3).saturating_mul(4))
    }
}

/// Only these codes may cross the child error boundary.
pub enum Failure {
    /// Unsupported or malformed document.
    Invalid,
    /// The document exceeds a limit.
    Limit,
    /// A required worker facility was unavailable.
    Unavailable,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn read_array<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn number(input: &mut impl Read) -> io::Result<usize> {
    Ok(u32::from_le_bytes(read_array(input)?) as usize)
}

fn field(value: usize) -> io::Result<[u8; 4]> {
    u32::try_from(value).map(u32::to_le_bytes).map_err(|_| invalid())
}

// Zero means success and -1 an ambiguous outcome. Neither proves denial.
fn outcome<T>(result: io::Result<T>) -> i32 {
    match result {
        Ok(_) => 0,
        Err(error) => error.raw_os_error().unwrap_or(-1),
    }
}

fn denied(code: i32) -> bool {
    io::Error::from_raw_os_error(code).kind() == io::ErrorKind::PermissionDenied
}

pub(super) fn hello(witness: Option<&Witness>) -> io::Result<Vec<u8>> {
    let mut bytes = MAGIC.to_vec();
    match witness {
        Some(target) => {
            bytes.extend(target.listener().local_addr()?.port().to_le_bytes());
            bytes.extend(target.suffix()?.as_bytes());
        }
        None => bytes.extend(0_u16.to_le_bytes()),
    }
    Ok(bytes)
}

/// Check the production confinement before accepting any untrusted bytes.
/// Call once as the worker's first action. A malformed exchange, unsuccessful
/// guard or failed resource limit prevents entry to the PDF parser.
pub fn receive() -> io::Result<(Vec<u8>, Limits)> {
    if !cfg!(target_os = "macos") || std::env::vars_os().next().is_some() {
        return Err(invalid());
    }
    setrlimit(Resource::RLIMIT_CORE, 0, 0)?;
    setrlimit(Resource::RLIMIT_CPU, 30, 30)?;
    setrlimit(Resource::RLIMIT_FSIZE, MAX_OUTPUT as u64, MAX_OUTPUT as u64)?;

    // The pipe itself is inherited. Reopening its device node by pathname
    // must be refused, including for a direct, unsandboxed worker invocation.
    if !denied(outcome(std::fs::File::open("/dev/fd/0"))) {
        return Err(invalid());
    }
    let mut input = io::stdin().lock();
    if &read_array::<4>(&mut input)? != MAGIC {
        return Err(invalid());
    }
    let port = u16::from_le_bytes(read_array(&mut input)?);
    let (file, network) = if port == 0 {
        (0, 0)
    } else {
        let suffix = read_array::<6>(&mut input)?;
        if !suffix.iter().all(u8::is_ascii_alphanumeric) {
            return Err(invalid());
        }
        let name = std::str::from_utf8(&suffix).map_err(|_| invalid())?;
        let file = match std::fs::File::open(format!("{SCRATCH}{name}/denied-sentinel.txt")) {
            // Even a successful open with a subsequent failed read is
            // access. Do not ingest anything beyond the fixed sentinel.
            Ok(mut source) => {
                let _ = source.read(&mut [0; 7]);
                0
            }
            Err(error) => error.raw_os_error().unwrap_or(-1),
        };
        let address = (Ipv4Addr::LOCALHOST, port).into();
        let network = outcome(TcpStream::connect_timeout(&address, Duration::from_secs(1)));
        (file, network)
    };
    {
        let mut output = io::stdout().lock();
        output.write_all(MAGIC)?;
        output.write_all(&std::process::id().to_le_bytes())?;
        output.write_all(&file.to_le_bytes())?;
        output.write_all(&network.to_le_bytes())?;
        output.flush()?;
    }
    if port != 0 && !(denied(file) && denied(network)) {
        return Err(invalid());
    }
    let pages = number(&mut input)?;
    let rendered = number(&mut input)?;
    let len = number(&mut input)?;
    if !(1..=MAX_PAGES).contains(&pages)
        || !(1..=MAX_RENDERED_BYTES).contains(&rendered)
        || !(1..=MAX_PDF_BYTES).contains(&len)
        || len + rendered > MAX_PDF_BYTES
    {
        return Err(invalid());
    }
    let mut pdf = vec![0; len];
    input.read_exact(&mut pdf)?;
    if input.read(&mut [0])? != 0 {
        return Err(invalid());
    }
    Ok((pdf, Limits { pages, characters: MAX_CHARACTERS, rendered }))
}

pub(super) fn receipt(
    bytes: &[u8; 16],
    pid: u32,
    witness: Option<&Witness>,
) -> Result<(), DocumentError> {
    let mut input = bytes.as_slice();
    if &read_array::<4>(&mut input)? != MAGIC || u32::from_le_bytes(read_array(&mut input)?) != pid {
        return Err(DocumentError::Unavailable);
    }
    let file = i32::from_le_bytes(read_array(&mut input)?);
    let network = i32::from_le_bytes(read_array(&mut input)?);
    if let Some(target) = witness {
        target.send(super::WorkerEvent::Attempts { pid, file, network })?;
        if denied(file) && denied(network) {
            return Ok(());
        }
    } else if file == 0 && network == 0 {
        return Ok(());
    }
    Err(DocumentError::Unavailable)
}

pub(super) fn header(limits: &Limits, len: usize) -> io::Result<[u8; 12]> {
    let mut bytes = [0; 12];
    let mut output = bytes.as_mut_slice();
    output.write_all(&field(limits.pages)?)?;
    output.write_all(&field(limits.rendered)?)?;
    output.write_all(&field(len)?)?;
    Ok(bytes)
}

/// Enforce the page budget at the Xberg count boundary and send both
/// operands. The parent includes every observation byte in the output cap.
pub fn guard_pages(count: usize, maximum: usize) -> Result<(), Failure> {
    let rejected = !(1..=maximum).contains(&count);
    let tag = if rejected { PAGE_LIMIT } else { PAGE_COUNT };
    let mut output = io::stdout().lock();
    output.write_all(&[tag]).map_err(|_| Failure::Unavailable)?;
    for value in [count, maximum] {
        output.write_all(&(value as u64).to_le_bytes()).map_err(|_| Failure::Unavailable)?;
    }
    output.flush().map_err(|_| Failure::Unavailable)?;
    if rejected {
        return Err(Failure::Limit);
    }
    Ok(())
}

/// Mark the entry to an Xberg text call at the zero-based source index.
pub fn enter_text(index: usize) -> Result<(), Failure> {
    enter(TEXT, index)
}

/// Mark the entry to full-page rendering at the zero-based source index.
pub fn enter_raster(index: usize) -> Result<(), Failure> {
    enter(RASTER, index)
}

fn enter(tag: u8, index: usize) -> Result<(), Failure> {
    if index >= MAX_PAGES {
        return Err(Failure::Limit);
    }
    let mut output = io::stdout().lock();
    output.write_all(&[tag, (index + 1) as u8]).map_err(|_| Failure::Unavailable)?;
    output.flush().map_err(|_| Failure::Unavailable)
}

/// Write one bounded result. Protocol or pipe errors must terminate the
/// worker without a second response.
pub fn respond(result: Result<Vec<Page>, Failure>) -> io::Result<()> {
    let mut output = io::stdout().lock();
    match result {
        Err(reason) => output.write_all(&[match reason {
            Failure::Invalid => 1,
            Failure::Limit => 2,
            Failure::Unavailable => 3,
        }])?,
        Ok(pages) => {
            if !(1..=MAX_PAGES).contains(&pages) {
                return Err(invalid());
            }
            output.write_all(&[0])?;
            output.write_all(&field(pages.len())?)?;
            let mut remaining = MAX_RENDERED_BYTES;
            for page in pages {
                remaining = remaining.checked_sub(page.rendered_bytes()).ok_or_else(invalid)?;
                for body in [page.text.as_bytes(), page.png.as_slice()] {
                    output.write_all(&field(body.len())?)?;
                    output.write_all(body)?;
                }
            }
        }
    }
    output.flush()
}

fn take<'a>(input: &mut &'a [u8]) -> io::Result<&'a [u8]> {
    let len = number(input)?;
    input.split_off(..len).ok_or_else(invalid)
}

pub(super) fn pages(
    mut bytes: &[u8],
    limits: &Limits,
    pid: u32,
    observe: &dyn Fn(MediaEvent),
) -> Result<Vec<Page>, DocumentError> {
    // A failure before Xberg supplied a page count has no stage records.
    let [tag] = read_array::<1>(&mut bytes)?;
    match tag {
        1 if bytes.is_empty() => return Err(DocumentError::Invalid),
        2 if bytes.is_empty() => return Err(DocumentError::Limit),
        PAGE_COUNT | PAGE_LIMIT => {}
        _ => return Err(DocumentError::Unavailable),
    }
    let operand = |input: &mut &[u8]| {
        usize::try_from(u64::from_le_bytes(read_array(input)?)).map_err(|_| invalid())
    };
    let actual = operand(&mut bytes)?;
    let maximum = operand(&mut bytes)?;
    let rejected = tag == PAGE_LIMIT;
    observe(MediaEvent::PageCount { pid, actual, maximum, rejected });
    if maximum != limits.pages || rejected == (1..=maximum).contains(&actual) {
        return Err(DocumentError::Unavailable);
    }
    if rejected {
        return Err(if bytes == [2] { DocumentError::Limit } else { DocumentError::Unavailable });
    }
    // Only accept a successful result after exactly one ordered pair of
    // entries per page. Permit an earlier error at any stage.
    for page in 1..=actual {
        for expected in [TEXT, RASTER] {
            match bytes {
                [1] => return Err(DocumentError::Invalid),
                [2] => return Err(DocumentError::Limit),
                _ => {}
            }
            let [entry, number] = read_array::<2>(&mut bytes)?;
            if entry != expected || usize::from(number) != page {
                return Err(DocumentError::Unavailable);
            }
            observe(if entry == TEXT {
                MediaEvent::PageText { pid, page }
            } else {
                MediaEvent::PageRaster { pid, page }
            });
        }
    }
    match read_array::<1>(&mut bytes)? {
        [0] => {}
        [1] if bytes.is_empty() => return Err(DocumentError::Invalid),
        [2] if bytes.is_empty() => return Err(DocumentError::Limit),
        _ => return Err(DocumentError::Unavailable),
    }
    let count = number(&mut bytes)?;
    if count != actual {
        return Err(DocumentError::Unavailable);
    }
    let mut pages = Vec::with_capacity(count);
    let mut rendered = limits.rendered;
    let mut characters = limits.characters;
    for index in 1..=count {
        let text = std::str::from_utf8(take(&mut bytes)?).map_err(|_| invalid())?;
        let content = text.strip_prefix(&format!("PDF page {index}:\n"))
            .and_then(|s| s.strip_suffix('\n')).ok_or_else(invalid)?;
        characters = characters.checked_sub(content.chars().count()).ok_or_else(invalid)?;
        let png = take(&mut bytes)?;
        let mut bounds = png.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR").ok_or_else(invalid)?;
        let width = u32::from_be_bytes(read_array(&mut bounds)?);
        let height = u32::from_be_bytes(read_array(&mut bounds)?);
        if !(1..=MAX_PAGE_PIXELS as u64).contains(&(u64::from(width) * u64::from(height))) {
            return Err(DocumentError::Unavailable);
        }
        let page = Page { text: text.to_owned(), png: png.to_vec() };
        rendered = rendered.checked_sub(page.rendered_bytes()).ok_or_else(invalid)?;
        pages.push(page);
    }
    if !bytes.is_empty() {
        return Err(DocumentError::Unavailable);
    }
    Ok(pages)
}
