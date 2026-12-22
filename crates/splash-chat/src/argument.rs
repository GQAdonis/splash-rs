//! Read a function parameter's JSON types for projection. This determines
//! how to interpret the model's text, independently of grammar enforcement.

use std::collections::HashMap;

use serde_json::Value;

/// Splash reserves five levels of its 128-level input depth for replay.
pub(crate) fn within_depth(value: &Value, depth: usize) -> bool {
    match value {
        Value::Object(fields) => depth <= 123 && fields.values().all(|v| within_depth(v, depth + 1)),
        Value::Array(items) => depth <= 123 && items.iter().all(|v| within_depth(v, depth + 1)),
        _ => true,
    }
}

const STRING: u8 = 1;
const INTEGER: u8 = 2;
const NUMBER: u8 = 4 | INTEGER;
const BOOLEAN: u8 = 8;
const NULL: u8 = 16;
const ARRAY: u8 = 32;
const OBJECT: u8 = 64;

fn type_name(value: &Value) -> Option<u8> {
    match value.as_str()?.trim().to_ascii_lowercase().as_str() {
        "string" | "str" | "text" => Some(STRING),
        "integer" | "int" => Some(INTEGER),
        "number" | "float" => Some(NUMBER),
        "boolean" | "bool" => Some(BOOLEAN),
        "null" => Some(NULL),
        "array" | "list" => Some(ARRAY),
        "object" | "dict" => Some(OBJECT),
        _ => None,
    }
}

fn kind(value: &Value) -> u8 {
    match value {
        Value::Null => NULL,
        Value::String(_) => STRING,
        Value::Bool(_) => BOOLEAN,
        Value::Array(_) => ARRAY,
        Value::Object(_) => OBJECT,
        Value::Number(_) if value.is_f64() => NUMBER & !INTEGER,
        Value::Number(_) => INTEGER,
    }
}

fn narrow(left: Option<u8>, right: Option<u8>) -> Option<u8> {
    match (left, right) {
        (Some(a), Some(b)) => Some(a & b),
        _ => left.or(right),
    }
}

/// Memoize by address within one immutable schema. Revisiting a node on its
/// own path contributes no type restriction. Never resolve an external URI.
struct Reader<'a> {
    root: &'a Value,
    cache: HashMap<(*const Value, bool), Option<u8>>,
    parameter: &'a str,
}

impl Reader<'_> {
    fn read(&mut self, node: &Value, argument: bool, depth: usize) -> Option<u8> {
        if depth > 64 {
            return None;
        }
        let key = (std::ptr::from_ref(node), argument);
        if let Some(result) = self.cache.get(&key) {
            return *result;
        }
        self.cache.insert(key, None);
        let union = node.get("anyOf").or_else(|| node.get("oneOf"));
        let mut types = match (argument, node.get("type")) {
            (false, _) => node
                .get("properties")
                .and_then(|fields| fields.get(self.parameter))
                .or_else(|| node.get("additionalProperties"))
                .and_then(|schema| self.read(schema, true, depth + 1)),
            (true, Some(Value::Array(types))) => types.iter().try_fold(0, |set, ty| {
                type_name(ty).map(|kind| set | kind)
            }),
            (true, Some(value)) => type_name(value),
            (true, None) => node.get("const").map(kind).or_else(|| {
                node.get("enum")?.as_array().map(|values| {
                    values.iter().fold(0, |set, value| set | kind(value))
                })
            }),
        };
        if (!argument || types.is_none())
            && let Some(members) = union.and_then(Value::as_array)
        {
            let alternatives = members
                .iter()
                .filter_map(|member| self.read(member, argument, depth + 1))
                .reduce(|a, b| a | b);
            types = narrow(types, alternatives);
        }
        if let Some(members) = node.get("allOf").and_then(Value::as_array) {
            for member in members {
                types = narrow(types, self.read(member, argument, depth + 1));
            }
        }
        let root = self.root;
        if let Some(target) = node.get("$ref")
            .and_then(Value::as_str)
            .and_then(|reference| reference.strip_prefix('#'))
            .and_then(|path| root.pointer(path))
        {
            types = narrow(types, self.read(target, argument, depth + 1));
        }
        self.cache.insert(key, types);
        types
    }
}

/// A missing type or string alone streams literally. Otherwise wait for
/// the complete value before choosing its JSON representation.
#[derive(Clone, Copy)]
pub(crate) struct Types(u8);

impl Types {
    pub(crate) fn of(schema: Option<&Value>, parameter: &str) -> Self {
        let Some(root) = schema else {
            return Self(0);
        };
        let mut reader = Reader { root, cache: HashMap::new(), parameter };
        Self(reader.read(root, false, 0).unwrap_or(0))
    }

    pub(crate) fn streams(self) -> bool {
        matches!(self.0, 0 | STRING)
    }

    pub(crate) fn convert(self, text: String) -> Value {
        let strings = self.0 & STRING != 0;
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            if within_depth(&value, 2)
                && (!strings || (!value.is_string() && self.0 & kind(&value) != 0))
            {
                return value;
            }
        } else if !strings {
            match text.trim() {
                "True" if self.0 & BOOLEAN != 0 => return Value::Bool(true),
                "False" if self.0 & BOOLEAN != 0 => return Value::Bool(false),
                "None" if self.0 & NULL != 0 => return Value::Null,
                _ => {}
            }
        }
        Value::String(text)
    }
}
