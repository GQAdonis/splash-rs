//! Finds the value of a top-level key in a JSON document without parsing or
//! rewriting the rest: `tokenizer.json` is read by a parser that holds its
//! key order and number spelling exact, so the document is cut, not
//! re-serialized.

use std::ops::Range;

/// The byte range of the value `key` holds in the top-level object of `json`,
/// or `None` where the document is not an object or lacks the key.
pub(crate) fn top_level_value(json: &str, key: &str) -> Option<Range<usize>> {
    let bytes = json.as_bytes();
    let mut at = skip_whitespace(bytes, 0);
    if bytes.get(at) != Some(&b'{') {
        return None;
    }
    at = skip_whitespace(bytes, at + 1);
    while bytes.get(at) == Some(&b'"') {
        let key_end = skip_string(bytes, at)?;
        // Both quotes are ASCII, so the name between them is whole characters.
        let name = json.get(at + 1..key_end - 1)?;
        at = skip_whitespace(bytes, key_end);
        if bytes.get(at) != Some(&b':') {
            return None;
        }
        let start = skip_whitespace(bytes, at + 1);
        let end = skip_value(bytes, start)?;
        if name == key {
            return Some(start..end);
        }
        at = skip_whitespace(bytes, end);
        if bytes.get(at) != Some(&b',') {
            return None;
        }
        at = skip_whitespace(bytes, at + 1);
    }
    None
}

/// The first index at or after `at` that holds no JSON whitespace.
fn skip_whitespace(bytes: &[u8], mut at: usize) -> usize {
    while matches!(bytes.get(at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

/// The index just past the string whose opening quote is at `at`.
fn skip_string(bytes: &[u8], at: usize) -> Option<usize> {
    let mut index = at + 1;
    loop {
        match *bytes.get(index)? {
            b'\\' => index += 2,
            b'"' => return Some(index + 1),
            _ => index += 1,
        }
    }
}

/// The index just past the value that starts at `at`.
fn skip_value(bytes: &[u8], at: usize) -> Option<usize> {
    match *bytes.get(at)? {
        b'"' => skip_string(bytes, at),
        b'{' | b'[' => skip_container(bytes, at),
        _ => {
            let ends_scalar = |byte: &u8| {
                matches!(byte, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r')
            };
            let length = bytes[at..]
                .iter()
                .take_while(|&byte| !ends_scalar(byte))
                .count();
            (length > 0).then_some(at + length)
        }
    }
}

/// The index just past the object or array that opens at `at`.
fn skip_container(bytes: &[u8], at: usize) -> Option<usize> {
    let mut depth = 0_usize;
    let mut index = at;
    loop {
        match *bytes.get(index)? {
            b'"' => {
                index = skip_string(bytes, index)?;
                continue;
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
        index += 1;
    }
}
