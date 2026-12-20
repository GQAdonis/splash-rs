//! Upstream's golden frame fixture: lines of a name and hexadecimal bytes.

use std::fmt;
use std::path::Path;

use crate::error::SupportError;

/// The comment that opens the client frames.
const CLIENT_HEADING: &str = "# Client frames.";
/// The comment that opens the engine events.
const EVENT_HEADING: &str = "# Engine events.";
/// The byte a negative control flips: the first payload byte, after the
/// 16-byte header, or the last byte of a shorter line.
const FLIP_OFFSET: usize = 16;

/// The part of the fixture a line belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// Frames a client writes.
    ClientFrames,
    /// Events the engine writes.
    EngineEvents,
    /// Lines that are not frames, such as the supervision budgets.
    Other,
}

/// One named line of the fixture.
#[derive(Clone, PartialEq, Eq)]
pub struct GoldenFrame {
    /// The line's name.
    pub name: String,
    /// The part of the fixture it is in.
    pub section: Section,
    /// The bytes as the fixture holds them.
    pub bytes: Vec<u8>,
    /// The bytes a check compares with or decodes: the fixture's, or the
    /// fixture's with one byte flipped for a negative control.
    pub reference: Vec<u8>,
}

/// Shows the name and the sizes, never the bytes.
impl fmt::Debug for GoldenFrame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GoldenFrame")
            .field("name", &self.name)
            .field("section", &self.section)
            .field("bytes", &self.bytes.len())
            .field("reference_differs", &(self.bytes != self.reference))
            .finish()
    }
}

/// Reads the fixture at `path`. With `flip_reference` every line's reference
/// bytes differ from the fixture in one bit.
///
/// # Errors
///
/// [`SupportError::Read`] where the file cannot be read and
/// [`SupportError::Fixture`] for a line that is not a name and hexadecimal
/// bytes.
pub fn load(path: &Path, flip_reference: bool) -> Result<Vec<GoldenFrame>, SupportError> {
    let text = std::fs::read_to_string(path).map_err(|source| SupportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse(&text, flip_reference)
}

/// Reads the fixture from its text.
///
/// # Errors
///
/// [`SupportError::Fixture`] for a line that is not a name and hexadecimal
/// bytes.
pub fn parse(text: &str, flip_reference: bool) -> Result<Vec<GoldenFrame>, SupportError> {
    let mut section = Section::Other;
    let mut after_blank = true;
    let mut frames = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            after_blank = true;
            continue;
        }
        if line.starts_with('#') {
            section = heading_section(line, after_blank, section);
            after_blank = false;
            continue;
        }
        after_blank = false;
        frames.push(parse_line(line, index + 1, section, flip_reference)?);
    }
    Ok(frames)
}

/// The section a comment line leaves the reader in. A comment that follows a
/// blank line and is neither heading starts a part that holds no frames.
fn heading_section(line: &str, after_blank: bool, current: Section) -> Section {
    match line {
        CLIENT_HEADING => Section::ClientFrames,
        EVENT_HEADING => Section::EngineEvents,
        _ if after_blank => Section::Other,
        _ => current,
    }
}

fn parse_line(
    line: &str,
    number: usize,
    section: Section,
    flip_reference: bool,
) -> Result<GoldenFrame, SupportError> {
    let (name, hex) = line.split_once(' ').ok_or(SupportError::Fixture {
        line: number,
        reason: "expected a name, a space and hexadecimal bytes",
    })?;
    let bytes = decode_hex(hex.trim()).ok_or(SupportError::Fixture {
        line: number,
        reason: "the bytes are not an even number of hexadecimal digits",
    })?;
    let reference = if flip_reference {
        flipped(&bytes)
    } else {
        bytes.clone()
    };
    Ok(GoldenFrame {
        name: name.to_owned(),
        section,
        bytes,
        reference,
    })
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return None;
    }
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let high = hex_value(*pair.first()?)?;
            let low = hex_value(*pair.get(1)?)?;
            Some((high << 4) | low)
        })
        .collect()
}

fn hex_value(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
}

/// A copy of `bytes` with the lowest bit of one byte changed.
fn flipped(bytes: &[u8]) -> Vec<u8> {
    let mut copy = bytes.to_vec();
    let offset = FLIP_OFFSET.min(bytes.len().saturating_sub(1));
    if let Some(byte) = copy.get_mut(offset) {
        *byte ^= 1;
    }
    copy
}
