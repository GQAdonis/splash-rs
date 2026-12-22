//! Qwen's XML call body, entered only after a native call token followed
//! by the complete function opening. Only closed values contribute JSON.

use std::collections::HashSet;

use crate::argument::Types;
use crate::output::invalid;
use crate::tools::is_tag_name;
use crate::{ChatError, OutputDelta, Tool, ToolChoice, ToolPolicy};

const PARAMETER: &str = "<parameter=";
const END_FUNCTION: &str = "</function>";
const END_VALUE: &str = "\n</parameter>\n";
const NEXT_VALUE: &str = "\n</parameter>\n<parameter=";
const LAST_VALUE: &str = "\n</parameter>\n</function>";
const MAX_DELTA_CHARS: usize = 16 * 1024;

enum State {
    Name,
    Arguments,
    Key,
    Value,
}

struct Parameter {
    name: String,
    types: Types,
    text: String,
    started: bool,
}

pub(crate) struct CallParser {
    index: usize,
    id: String,
    state: State,
    tool: Option<Tool>,
    pending: String,
    names: HashSet<String>,
    parameter: Option<Parameter>,
}

impl CallParser {
    pub(crate) fn new(index: usize, request_id: u64) -> Self {
        Self {
            index,
            id: format!("call_{request_id:016x}_{index}"),
            state: State::Name,
            tool: None,
            pending: String::new(),
            names: HashSet::new(),
            parameter: None,
        }
    }

    /// Read one run of ordinary text or the native closing token. A returned
    /// suffix belongs to the answer following the finished invocation.
    pub(crate) fn push(
        &mut self,
        text: &str,
        close: bool,
        policy: &ToolPolicy,
        events: &mut Vec<OutputDelta>,
    ) -> Result<Option<String>, ChatError> {
        self.pending.push_str(text);
        loop {
            match self.state {
                State::Name | State::Key => {
                    let Some((name, rest)) = self.pending.split_once('>') else {
                        if close || self.pending.chars().count() > 256 {
                            return Err(invalid("invalid function or parameter header"));
                        }
                        return Ok(None);
                    };
                    let name = name.trim_matches([' ', '\t', '\n', '\r']).to_owned();
                    self.pending = rest.to_owned();
                    if matches!(self.state, State::Name) {
                        self.begin(name, policy, events)?;
                        self.state = State::Arguments;
                    } else {
                        self.parameter = if name.is_empty() || !self.names.insert(name.clone()) {
                            // A duplicate parameter retains its first value.
                            None
                        } else {
                            let types = Types::of(self.tool.as_ref().and_then(Tool::parameters), &name);
                            if types.streams() {
                                emit(events, self.index, format!("{}\"", self.key(&name)?));
                            }
                            Some(Parameter { name, types, text: String::new(), started: false })
                        };
                        self.state = State::Value;
                    }
                }
                State::Arguments => {
                    match first_marker(&self.pending, PARAMETER, END_FUNCTION) {
                        Some((at, true)) => {
                            self.pending.drain(..at + PARAMETER.len());
                            self.state = State::Key;
                        }
                        Some((at, false)) => {
                            self.pending.drain(..at + END_FUNCTION.len());
                            break;
                        }
                        None if close => break,
                        None => {
                            let retained = partial(&self.pending, &[PARAMETER, END_FUNCTION]);
                            self.pending.drain(..self.pending.len() - retained);
                            return Ok(None);
                        }
                    }
                }
                State::Value => {
                    let end = if close {
                        self.pending.strip_suffix(END_VALUE).map(str::len)
                    } else {
                        first_marker(&self.pending, NEXT_VALUE, LAST_VALUE).map(|(at, _)| at)
                    };
                    if close && end.is_none() {
                        return Err(invalid("call closed inside a parameter"));
                    }
                    let ready = end.unwrap_or_else(|| {
                        self.pending.len() - partial(&self.pending, &[NEXT_VALUE, LAST_VALUE])
                    });
                    if let Some(param) = self.parameter.as_mut() {
                        let mut text = self.pending.get(..ready).ok_or(ChatError::DecodeDiverged)?;
                        if !param.started && !text.is_empty() {
                            param.started = true;
                            text = text.strip_prefix('\n').unwrap_or(text);
                        }
                        if param.types.streams() && !text.is_empty() {
                            let escaped = serde_json::to_string(text).map_err(|_| ChatError::Decode)?;
                            let fragment = escaped.strip_prefix('"')
                                .and_then(|s| s.strip_suffix('"')).ok_or(ChatError::Decode)?;
                            emit(events, self.index, fragment.to_owned());
                        } else {
                            param.text.push_str(text);
                        }
                    }
                    self.pending.drain(..ready);
                    if end.is_none() {
                        return Ok(None);
                    }
                    self.pending.drain(..END_VALUE.len());
                    if let Some(param) = self.parameter.take() {
                        let fragment = if param.types.streams() {
                            "\"".to_owned()
                        } else {
                            let value = param.types.convert(param.text);
                            let encoded = serde_json::to_string(&value).map_err(|_| ChatError::Decode)?;
                            format!("{}{encoded}", self.key(&param.name)?)
                        };
                        emit(events, self.index, fragment);
                    }
                    self.state = State::Arguments;
                }
            }
        }
        emit(events, self.index, "}".to_owned());
        Ok(Some(std::mem::take(&mut self.pending)))
    }

    fn key(&self, name: &str) -> Result<String, ChatError> {
        let separator = if self.names.len() == 1 { "" } else { "," };
        let key = serde_json::to_string(name).map_err(|_| ChatError::Decode)?;
        Ok(format!("{separator}{key}:"))
    }

    fn begin(
        &mut self,
        name: String,
        policy: &ToolPolicy,
        events: &mut Vec<OutputDelta>,
    ) -> Result<(), ChatError> {
        if !is_tag_name(&name) || (self.index > 0 && !policy.parallel()) {
            return Err(invalid("invalid function name or call count"));
        }
        let tool = policy.declarations().iter().find(|tool| tool.name() == name.as_str())
            .or_else(|| {
                let mut folded = policy.declarations().iter()
                    .filter(|tool| tool.name().eq_ignore_ascii_case(&name));
                let first = folded.next()?;
                folded.next().is_none().then_some(first)
            });
        let name = tool.map_or(name, |tool| tool.name().to_owned());
        if matches!(policy.choice(), ToolChoice::None)
            || matches!(policy.choice(), ToolChoice::Named(forced) if forced != &name)
        {
            return Err(invalid("function does not match tool choice"));
        }
        self.tool = tool.cloned();
        events.push(OutputDelta::ToolStart { index: self.index, id: self.id.clone(), name });
        emit(events, self.index, "{".to_owned());
        Ok(())
    }
}

fn first_marker(text: &str, first: &str, second: &str) -> Option<(usize, bool)> {
    match (text.find(first), text.find(second)) {
        (Some(a), Some(b)) => Some((a.min(b), a < b)),
        (Some(a), None) => Some((a, true)),
        (None, Some(b)) => Some((b, false)),
        _ => None,
    }
}

/// All layout markers are ASCII. A retained suffix starts on a UTF-8 boundary.
fn partial(text: &str, markers: &[&str]) -> usize {
    markers.iter().filter_map(|marker| {
        (1..marker.len()).rev().find(|&size| {
            marker.get(..size).is_some_and(|prefix| text.ends_with(prefix))
        })
    }).max().unwrap_or(0)
}

fn emit(events: &mut Vec<OutputDelta>, index: usize, fragment: String) {
    if fragment.len() <= MAX_DELTA_CHARS {
        events.push(OutputDelta::ToolArguments { index, fragment });
        return;
    }
    let mut rest = fragment.as_str();
    while let Some((end, _)) = rest.char_indices().nth(MAX_DELTA_CHARS) {
        let (chunk, tail) = rest.split_at(end);
        events.push(OutputDelta::ToolArguments { index, fragment: chunk.to_owned() });
        rest = tail;
    }
    events.push(OutputDelta::ToolArguments { index, fragment: rest.to_owned() });
}
