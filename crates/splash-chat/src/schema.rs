//! Check schemas before any grammar compilation or reference lookup. The
//! response validator receives exactly the subset used for generation.

use std::fmt;

use llguidance::api::TopLevelGrammar;
use serde_json::{Map, Value};

use crate::pattern::{Observer, Pattern, PatternLimits};
use crate::validation::{self, ResponseValidator, ValidationEvent};
use crate::{ChatError, ProjectionEnd, ToolPolicy, grammar};

/// Format of the answer outside reasoning and function calls.
#[derive(Clone, Default, PartialEq, Eq)]
pub enum ResponseFormat {
    /// Ordinary chat text.
    #[default]
    Text,
    /// A single JSON object.
    JsonObject,
    /// A JSON document subject to the supplied schema.
    JsonSchema {
        /// Schema for the final answer.
        schema: Value,
        /// Refuse assertions the grammar cannot guarantee.
        strict: bool,
    },
}

impl ResponseFormat {
    /// Whether a naturally completed answer must be JSON.
    #[must_use]
    pub fn structured(&self) -> bool {
        !matches!(self, Self::Text)
    }
}

impl fmt::Debug for ResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text => f.write_str("Text"),
            Self::JsonObject => f.write_str("JsonObject"),
            Self::JsonSchema { strict, .. } => {
                f.debug_struct("JsonSchema").field("strict", strict).finish_non_exhaustive()
            }
        }
    }
}

impl TryFrom<&Value> for ResponseFormat {
    type Error = ChatError;

    fn try_from(value: &Value) -> Result<Self, ChatError> {
        if value.is_null() {
            return Ok(Self::Text);
        }
        match value.get("type").and_then(Value::as_str) {
            Some("text") => Ok(Self::Text),
            Some("json_object") => Ok(Self::JsonObject),
            Some("json_schema") => {
                let wrapper = value.get("json_schema").ok_or_else(invalid_response)?;
                let schema = wrapper.get("schema").ok_or_else(invalid_response)?;
                check_depth(schema, Policy::Response)?;
                let strict = match wrapper.get("strict") {
                    None | Some(Value::Null) => false,
                    Some(Value::Bool(strict)) => *strict,
                    _ => return Err(invalid_response()),
                };
                Ok(Self::JsonSchema { schema: schema.clone(), strict })
            }
            _ => Err(invalid_response()),
        }
    }
}

/// Grammar and response validator scoped to a single generation.
pub struct ConstraintPlan {
    pub(crate) grammar: Option<TopLevelGrammar>,
    response: Option<Vec<u8>>,
}

impl fmt::Debug for ConstraintPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConstraintPlan")
            .field("requires_masks", &self.requires_masks())
            .field("structured", &self.structured())
            .finish()
    }
}

impl ConstraintPlan {
    /// Compile on a blocking worker before dispatch.
    ///
    /// # Errors
    /// Rejects invalid schemas and strict responses with unsupported assertions.
    pub fn compile(
        tools: &ToolPolicy,
        format: &ResponseFormat,
        thinking: bool,
    ) -> Result<Self, ChatError> {
        let schema = match format {
            ResponseFormat::Text => None,
            ResponseFormat::JsonObject => {
                let mut fields = Map::new();
                fields.insert("type".into(), Value::from("object"));
                Some(Value::Object(fields))
            }
            ResponseFormat::JsonSchema { schema, strict } => {
                let policy = if *strict { Policy::Response } else { Policy::BestEffort };
                Some(normalize(schema, policy)?)
            }
        };
        // Refuse invalid schemas before dispatch. Keep only the exact normalized
        // schema for the disposable validator, not a second live matcher.
        let response = schema.as_ref().map(|schema| {
            ResponseValidator::compile(schema)?;
            serde_json::to_vec(schema).map_err(|_| invalid_response())
        }).transpose()?;
        let grammar = if response.is_some() || tools.constrained() {
            Some(grammar::compile(tools, schema.as_ref(), thinking)?)
        } else {
            None
        };
        Ok(Self { grammar, response })
    }

    /// Whether the engine needs a mask provider.
    #[must_use]
    pub fn requires_masks(&self) -> bool {
        self.grammar.is_some()
    }

    /// Whether the projector should preserve JSON outside tool calls.
    #[must_use]
    pub fn structured(&self) -> bool {
        self.response.is_some()
    }

    /// Check a completed answer in an isolated process before reporting
    /// success. Calls, length limits and client stops bypass postvalidation.
    ///
    /// # Errors
    /// Returns OutputValidationFailed for invalid output or exhausted budgets.
    pub fn validate_output(
        &self,
        end: &ProjectionEnd,
        limits: PatternLimits,
        cancelled: impl Fn() -> bool,
        patterns: Option<&dyn Observer>,
        observe: impl Fn(ValidationEvent),
    ) -> Result<(), ChatError> {
        if end.natural_answer()
            && let Some(schema) = &self.response
        {
            validation::check(schema, &end.output.content, limits, cancelled, patterns, observe)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Policy {
    Response,
    BestEffort,
    Tool,
}

impl Policy {
    fn invalid(self) -> ChatError {
        if self == Self::Tool { invalid_tool() } else { invalid_response() }
    }
}

pub(crate) fn invalid_response() -> ChatError {
    ChatError::InvalidField {
        field: "response_format",
        requirement: "a supported response format with a valid local schema",
    }
}

pub(crate) fn invalid_tool() -> ChatError {
    ChatError::InvalidField {
        field: "tools",
        requirement: "valid local schemas for strict functions with object arguments",
    }
}

pub(crate) fn strict_tool(schema: Option<&Value>) -> Result<Value, ChatError> {
    normalize(schema.unwrap_or(&Value::Bool(true)), Policy::Tool)
}

fn check_depth(value: &Value, policy: Policy) -> Result<(), ChatError> {
    if !value.is_object() && !value.is_boolean() {
        return Err(policy.invalid());
    }
    let mut pending = vec![(value, 1)];
    while let Some((node, depth)) = pending.pop() {
        if depth > 64 && matches!(node, Value::Array(_) | Value::Object(_)) {
            return Err(policy.invalid());
        }
        match node {
            Value::Object(map) => pending.extend(map.values().map(|v| (v, depth + 1))),
            Value::Array(items) => pending.extend(items.iter().map(|v| (v, depth + 1))),
            _ => {}
        }
    }
    Ok(())
}

type Fields = Map<String, Value>;

// Visit schema positions only. Property names, enum objects and example
// data can themselves be spelled like keywords.
pub(crate) fn visit(
    value: &mut Value,
    apply: &mut impl FnMut(&mut Fields) -> Result<(), ChatError>,
) -> Result<(), ChatError> {
    let Some(node) = value.as_object_mut() else {
        return Ok(());
    };
    for (key, child) in node.iter_mut() {
        match key.as_str() {
            "properties" | "patternProperties" | "$defs" | "definitions"
            | "dependentSchemas" | "dependencies" => {
                if let Value::Object(children) = child {
                    for schema in children.values_mut() {
                        visit(schema, apply)?;
                    }
                }
            }
            "allOf" | "anyOf" | "oneOf" | "prefixItems" | "items" | "extends" => {
                if let Value::Array(children) = child {
                    for schema in children {
                        visit(schema, apply)?;
                    }
                } else {
                    visit(child, apply)?;
                }
            }
            "additionalItems" | "contains" | "additionalProperties" | "unevaluatedItems"
            | "unevaluatedProperties" | "propertyNames" | "not" | "if" | "then" | "else"
            | "contentSchema" => visit(child, apply)?,
            _ => {}
        }
    }
    apply(node)
}

fn normalize(schema: &Value, policy: Policy) -> Result<Value, ChatError> {
    check_depth(schema, policy)?;
    let mut output = schema.clone();
    visit(&mut output, &mut |fields| {
        if let Some(dialect) = fields.get("$schema") {
            // Only the embedded meta-schemas can be selected.
            match dialect.as_str().map(|uri| uri.strip_suffix('#').unwrap_or(uri)) {
                Some(
                    "http://json-schema.org/draft-04/schema"
                    | "http://json-schema.org/draft-06/schema"
                    | "http://json-schema.org/draft-07/schema"
                    | "https://json-schema.org/draft/2019-09/schema"
                    | "https://json-schema.org/draft/2020-12/schema",
                ) => {}
                _ => return Err(policy.invalid()),
            }
        }
        for keyword in ["$ref", "$dynamicRef", "$recursiveRef"] {
            if let Some(reference) = fields.get(keyword) {
                let fragment = reference.as_str()
                    .and_then(|s| s.strip_prefix('#'))
                    .ok_or_else(|| policy.invalid())?;
                if fragment.starts_with('/') && !local_schema(schema, fragment) {
                    return Err(policy.invalid());
                }
            }
        }
        Ok(())
    })?;
    jsonschema::meta::validate(schema).map_err(|_| policy.invalid())?;
    visit(&mut output, &mut |fields| enforce(fields, policy))?;
    Ok(output)
}

// A pointer into a default, enum or unknown extension would treat unchecked
// instance data as a schema and could bypass both policy and budget checks.
fn local_schema(root: &Value, fragment: &str) -> bool {
    if fragment.contains('%') || root.pointer(fragment).is_none() {
        return false;
    }
    let mut parts = fragment.split('/').skip(1).peekable();
    while let Some(key) = parts.next() {
        match key {
            "properties" | "patternProperties" | "$defs" | "definitions" | "dependentSchemas"
            | "dependencies" | "prefixItems" | "allOf" | "anyOf" | "oneOf" => {
                if parts.next().is_none() {
                    return false;
                }
            }
            "items" | "extends" => {
                if parts.peek().is_some_and(|next| next.parse::<usize>().is_ok()) {
                    parts.next();
                }
            }
            "additionalItems" | "contains" | "additionalProperties" | "unevaluatedItems"
            | "unevaluatedProperties" | "propertyNames" | "not" | "if" | "then" | "else"
            | "contentSchema" => {}
            _ => return false,
        }
    }
    true
}

fn enforce(fields: &mut Fields, policy: Policy) -> Result<(), ChatError> {
    // Never let a client override compiler settings, including whitespace.
    fields.shift_remove("x-guidance");
    let conditional = fields.contains_key("then") || fields.contains_key("else");
    let mut unsupported = false;
    fields.retain(|key, value| {
        let empty = matches!(value, Value::Object(map) if map.is_empty());
        let idle = match key.as_str() {
            "not" | "contains" | "$dynamicRef" | "$recursiveRef" | "divisibleBy" => false,
            "if" => !conditional,
            "then" | "else" | "minContains" | "maxContains" => true,
            "uniqueItems" => value.as_bool() == Some(false),
            "dependentSchemas" | "dependentRequired" | "dependencies" | "patternProperties" => empty,
            "propertyNames" | "unevaluatedProperties" | "unevaluatedItems" => {
                empty || value.as_bool() == Some(true)
            }
            "extends" => empty || matches!(value, Value::Array(items) if items.is_empty()),
            "disallow" => matches!(value, Value::Array(items) if items.is_empty()),
            "minItems" | "maxItems" | "multipleOf" if value.as_f64().is_some_and(|n| n > 256.0) => false,
            "pattern" if !value.as_str().is_some_and(|s| {
                grammar::supports_pattern(s) && (policy == Policy::Tool || Pattern::compile(s).is_ok())
            }) => false,
            _ => return true,
        };
        unsupported |= !idle;
        false
    });
    if let Some(branches) = fields.shift_remove("oneOf") {
        unsupported |= matches!(&branches, Value::Array(items) if items.len() > 1);
        if let Some(other) = fields.insert("anyOf".into(), branches) {
            let mut union = Map::new();
            union.insert("anyOf".into(), other);
            let all = fields.entry("allOf").or_insert(Value::Array(Vec::new()));
            all.as_array_mut().ok_or_else(|| policy.invalid())?.push(Value::Object(union));
        }
    }
    if unsupported && policy == Policy::Response {
        return Err(ChatError::InvalidField {
            field: "response_format",
            requirement: "only assertions enforceable by the strict output grammar",
        });
    }
    if policy == Policy::Tool && !["$ref", "allOf", "anyOf"].iter().any(|k| fields.contains_key(*k)) {
        let has_type = |name| match fields.get("type") {
            Some(Value::Array(types)) => types.iter().any(|ty| ty.as_str() == Some(name)),
            Some(value) => value.as_str() == Some(name),
            None => fields.contains_key(if name == "object" { "properties" } else { "prefixItems" }),
        };
        let object = has_type("object");
        let array = has_type("array");
        if object {
            fields.entry("additionalProperties").or_insert(Value::Bool(false));
        }
        if array {
            let key = if matches!(fields.get("items"), Some(Value::Array(_))) {
                "additionalItems"
            } else {
                "items"
            };
            fields.entry(key).or_insert(Value::Bool(false));
        }
    }
    Ok(())
}
