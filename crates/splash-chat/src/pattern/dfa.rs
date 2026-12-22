//! Construct a finite transition table before any answer is available. Searching
//! never invokes the regex compiler or allocates lazy states on the request path.

use std::collections::HashMap;

use llguidance::derivre::{Regex, RegexBuilder, StateID};

use super::PatternError;

// Use the grammar compiler's property-search fuel limit. Also bound the
// reachable states separately: a small source can expand exponentially.
const FUEL: u64 = 10_000;
const MAX_ROWS: usize = 10_002; // up to 10,000 repeats, start and dead
const TABLE_BYTES: usize = 8 * 1024 * 1024;

type Row = [u16; 256];

pub(super) struct Dfa {
    pub initial: u16,
    accepting: Vec<bool>,
    rows: Vec<Row>,
    pairs: Option<Pairs>,
}

impl Dfa {
    pub fn compile(source: &str) -> Result<Self, PatternError> {
        // LLGuidance's rewrite drops a dangling escape. Never turn that into
        // a different valid expression.
        let escapes = source.bytes().rev().take_while(|&b| b == b'\\').count();
        if !escapes.is_multiple_of(2) {
            return Err(PatternError::Unsupported);
        }
        let mut builder = RegexBuilder::new();
        let expression = builder
            .mk_regex_for_serach(&llguidance::regex_to_lark(source, "dw"))
            .map_err(|_| PatternError::Unsupported)?;
        let mut regex = builder
            .into_regex_limited(expression, FUEL)
            .map_err(|_| PatternError::Unsupported)?;
        let mut pending = Pending::default();
        pending.insert(StateID::DEAD)?;
        let initial = pending.insert(regex.initial_state())?;
        let mut rows = Vec::new();
        let mut accepting = Vec::new();
        while let Some(&state) = pending.states.get(rows.len()) {
            if regex.num_bytes() > TABLE_BYTES {
                return Err(PatternError::Complexity);
            }
            accepting.push(regex.is_accepting(state));
            let mut row = [0; 256];
            for byte in u8::MIN..=u8::MAX {
                row[usize::from(byte)] = pending.insert(regex.transition(state, byte))?;
            }
            rows.push(row);
        }
        let pairs = Pairs::build(&regex, &rows)?;
        Ok(Self {
            initial,
            accepting,
            rows,
            pairs,
        })
    }

    pub fn accepts(&self, state: u16) -> Result<bool, PatternError> {
        self.accepting
            .get(usize::from(state))
            .copied()
            .ok_or(PatternError::InvalidState)
    }

    pub fn advance(&self, mut state: u16, bytes: &[u8]) -> Result<u16, PatternError> {
        let tail = if let Some(pairs) = &self.pairs {
            let (words, tail) = bytes.as_chunks::<2>();
            for &[first, second] in words {
                let symbol =
                    pairs.classes[usize::from(first)] << 4 | pairs.classes[usize::from(second)];
                state = transition(&pairs.rows, state, symbol)?;
            }
            tail
        } else {
            bytes
        };
        for &byte in tail {
            state = transition(&self.rows, state, byte)?;
        }
        Ok(state)
    }
}

fn transition(rows: &[Row], state: u16, symbol: u8) -> Result<u16, PatternError> {
    let row = rows
        .get(usize::from(state))
        .ok_or(PatternError::InvalidState)?;
    Ok(row[usize::from(symbol)])
}

#[derive(Default)]
struct Pending {
    states: Vec<StateID>,
    indices: HashMap<StateID, u16>,
}

impl Pending {
    fn insert(&mut self, state: StateID) -> Result<u16, PatternError> {
        if let Some(&index) = self.indices.get(&state) {
            return Ok(index);
        }
        if self.states.len() >= MAX_ROWS {
            return Err(PatternError::Complexity);
        }
        let index = u16::try_from(self.states.len()).map_err(|_| PatternError::Complexity)?;
        self.indices.insert(state, index);
        self.states.push(state);
        Ok(index)
    }
}

// When the alphabet fits in a nibble, two symbols still fit a single
// byte-indexed transition. Composition preserves the absorbing dead state.
struct Pairs {
    classes: [u8; 256],
    rows: Vec<Row>,
}

impl Pairs {
    fn build(regex: &Regex, rows: &[Row]) -> Result<Option<Self>, PatternError> {
        let count = regex.alpha().len();
        if count > 16 || std::mem::size_of_val(rows) > TABLE_BYTES / 2 {
            return Ok(None);
        }
        let mut classes = [0; 256];
        let mut representatives = [0; 16];
        for byte in u8::MIN..=u8::MAX {
            let class = regex.alpha().map(byte);
            classes[usize::from(byte)] =
                u8::try_from(class).map_err(|_| PatternError::InvalidState)?;
            let slot = representatives
                .get_mut(class)
                .ok_or(PatternError::InvalidState)?;
            *slot = byte;
        }
        let mut composed = Vec::with_capacity(rows.len());
        for row in rows {
            let mut pair = [0; 256];
            for (index, slot) in pair.iter_mut().enumerate() {
                let first = representatives[index >> 4];
                let second = representatives[index & 15];
                *slot = transition(rows, row[usize::from(first)], second)?;
            }
            composed.push(pair);
        }
        Ok(Some(Self {
            classes,
            rows: composed,
        }))
    }
}
