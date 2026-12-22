//! Transformers' tojson filter emits UTF-8, preserves declaration order and
//! separates entries with spaces. HTML escaping would change the prompt.

use std::io::{self, Write};

use minijinja::{Error, ErrorKind, Value};
use serde::Serialize;
use serde_json::Serializer;
use serde_json::ser::Formatter;

struct Spaced;

impl Formatter for Spaced {
    fn begin_array_value<W: Write + ?Sized>(&mut self, out: &mut W, first: bool) -> io::Result<()> {
        if !first {
            out.write_all(b", ")?;
        }
        Ok(())
    }

    fn begin_object_key<W: Write + ?Sized>(&mut self, out: &mut W, first: bool) -> io::Result<()> {
        self.begin_array_value(out, first)
    }

    fn begin_object_value<W: Write + ?Sized>(&mut self, out: &mut W) -> io::Result<()> {
        out.write_all(b": ")
    }
}

pub(crate) fn to_json(value: &Value) -> Result<String, Error> {
    let mut serializer = Serializer::with_formatter(Vec::new(), Spaced);
    value
        .serialize(&mut serializer)
        .map_err(|_| Error::from(ErrorKind::BadSerialization))?;
    String::from_utf8(serializer.into_inner())
        .map_err(|_| Error::from(ErrorKind::BadSerialization))
}
