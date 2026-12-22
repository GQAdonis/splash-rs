//! Function declarations, selection and replay. The template sees all
//! declarations, even when the generation policy permits only a subset.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use serde_json::{Map, Value};
use tokenizers::normalizers::NFC;
use tokenizers::pipeline::Normalize;

use crate::ChatError;

/// A checked function declaration. Keep the original JSON field order and
/// extensions for rendering. The output parser shares it with preparation.
#[derive(Clone, PartialEq, Eq)]
pub struct Tool(Arc<Declaration>);

#[derive(PartialEq, Eq)]
struct Declaration {
    name: String,
    strict: bool,
    value: Value,
}

impl Tool {
    /// Accept a function declaration, supplying the implicit function type.
    ///
    /// # Errors
    /// Rejects invalid tag names, kinds, parameter shapes and strict flags.
    /// The constraint compiler handles the schema dialect and references.
    pub fn try_new(value: Value) -> Result<Self, ChatError> {
        let Value::Object(mut fields) = value else {
            return Err(invalid_tools("an array of function declarations"));
        };
        match fields.get("type") {
            None | Some(Value::Null) => {
                let mut typed = Map::new();
                typed.insert("type".into(), Value::String("function".into()));
                typed.extend(fields.into_iter().filter(|(key, _)| key != "type"));
                fields = typed;
            }
            Some(Value::String(kind)) if kind == "function" => {}
            _ => return Err(invalid_tools("function tools only")),
        }
        let function = fields
            .get("function")
            .and_then(Value::as_object)
            .ok_or_else(|| invalid_tools("function objects"))?;
        let name = function
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| is_tag_name(name))
            .ok_or_else(|| invalid_tools("functions with valid NFC tag names"))?;
        if !matches!(
            function.get("parameters"),
            None | Some(Value::Null | Value::Object(_) | Value::Bool(_))
        ) {
            return Err(invalid_tools("functions with object or boolean schemas"));
        }
        let strict = match function.get("strict") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(value)) => *value,
            _ => return Err(invalid_tools("functions with boolean strict flags")),
        };
        Ok(Self(Arc::new(Declaration {
            name: name.to_owned(),
            strict,
            value: Value::Object(fields),
        })))
    }

    /// The full declaration, including its function wrapper.
    #[must_use]
    pub fn declaration(&self) -> &Value {
        &self.0.value
    }

    /// Name as written in a function tag.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// Whether generation must enforce this function's schema.
    #[must_use]
    pub fn strict(&self) -> bool {
        self.0.strict
    }

    /// A missing or null schema denotes the empty schema.
    #[must_use]
    pub fn parameters(&self) -> Option<&Value> {
        self.declaration()
            .get("function")?
            .get("parameters")
            .filter(|schema| !schema.is_null())
    }
}

impl fmt::Debug for Tool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tool")
            .field("strict", &self.strict())
            .finish_non_exhaustive()
    }
}

/// The limits on names embedded in Splash's function and parameter tags.
pub(crate) fn is_tag_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= 256
        && name.trim_matches([' ', '\t']) == name
        && !name.contains(['<', '>', '\n', '\r'])
        && NFC.normalize(name).is_ok_and(|normalized| normalized == name)
}

fn invalid_tools(requirement: &'static str) -> ChatError {
    ChatError::InvalidField {
        field: "tools",
        requirement,
    }
}

/// Which declarations may be called during this generation.
#[derive(Clone, Default, PartialEq, Eq)]
pub enum ToolChoice {
    /// Allow a normal answer or calls.
    #[default]
    Auto,
    /// Show declarations but forbid calls.
    None,
    /// Require at least one call.
    Required,
    /// Require exactly one call to this function.
    Named(String),
}

impl TryFrom<&Value> for ToolChoice {
    type Error = ChatError;

    fn try_from(value: &Value) -> Result<Self, ChatError> {
        let invalid = ChatError::InvalidField {
            field: "tool_choice",
            requirement: "auto, none, required or a named function",
        };
        match value {
            Value::Null => Ok(Self::Auto),
            Value::String(choice) => match choice.as_str() {
                "auto" => Ok(Self::Auto),
                "none" => Ok(Self::None),
                "required" => Ok(Self::Required),
                _ => Err(invalid),
            },
            Value::Object(fields) => {
                match fields.get("type") {
                    None | Some(Value::Null) => {}
                    Some(Value::String(kind)) if kind == "function" => {}
                    _ => return Err(invalid),
                }
                fields
                    .get("function")
                    .and_then(|function| function.get("name"))
                    .and_then(Value::as_str)
                    .map(|name| Self::Named(name.to_owned()))
                    .ok_or(invalid)
            }
            _ => Err(invalid),
        }
    }
}

impl fmt::Debug for ToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Auto => "Auto",
            Self::None => "None",
            Self::Required => "Required",
            Self::Named(_) => "Named",
        })
    }
}

/// The renderer, grammar and output projector share this selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolPolicy {
    declarations: Vec<Tool>,
    choice: ToolChoice,
    parallel: bool,
}

impl ToolPolicy {
    pub(crate) fn resolve(
        declarations: Vec<Tool>,
        choice: &ToolChoice,
        parallel: Option<bool>,
    ) -> Result<Self, ChatError> {
        let mut names = HashSet::with_capacity(declarations.len());
        for tool in &declarations {
            if !names.insert(tool.name()) {
                return Err(invalid_tools("functions with distinct names"));
            }
        }
        let invalid = match choice {
            ToolChoice::Named(name) => !names.contains(name.as_str()),
            ToolChoice::Required => names.is_empty(),
            ToolChoice::Auto | ToolChoice::None => false,
        };
        if invalid {
            return Err(ChatError::InvalidField {
                field: "tool_choice",
                requirement: "compatible with the declared functions",
            });
        }
        Ok(Self {
            declarations,
            choice: choice.clone(),
            parallel: parallel.unwrap_or(true) && !matches!(choice, ToolChoice::Named(_)),
        })
    }

    /// Every tool in declaration order, including system declarations.
    #[must_use]
    pub fn declarations(&self) -> &[Tool] {
        &self.declarations
    }

    /// The selection, including a forced function's identity.
    #[must_use]
    pub fn choice(&self) -> &ToolChoice {
        &self.choice
    }

    /// Only the tools the model can invoke on this turn.
    pub fn allowed(&self) -> impl Iterator<Item = &Tool> {
        self.declarations.iter().filter(move |tool| match &self.choice {
            ToolChoice::None => false,
            ToolChoice::Named(name) => tool.name() == name.as_str(),
            ToolChoice::Required | ToolChoice::Auto => true,
        })
    }

    /// Whether the turn must contain a call.
    #[must_use]
    pub fn required(&self) -> bool {
        matches!(self.choice, ToolChoice::Required | ToolChoice::Named(_))
    }

    /// Whether several calls can complete in a turn.
    #[must_use]
    pub fn parallel(&self) -> bool {
        self.parallel
    }

    /// Whether the tool selection requires a grammar.
    #[must_use]
    pub fn constrained(&self) -> bool {
        !self.declarations.is_empty()
            && (self.choice != ToolChoice::Auto
                || !self.parallel
                || self.allowed().any(Tool::strict))
    }
}

/// Arguments in historical assistant messages. Malformed history may be
/// shown as text, but must never become an executable call.
#[derive(Clone, PartialEq, Eq)]
pub enum CallArguments {
    /// A complete JSON object.
    Object(Map<String, Value>),
    /// The unparsed spelling of a partial or non-object value.
    Incomplete(String),
}

impl TryFrom<Value> for CallArguments {
    type Error = ChatError;

    fn try_from(value: Value) -> Result<Self, ChatError> {
        Ok(match value {
            Value::Null => Self::Object(Map::new()),
            Value::Object(object) => Self::Object(object),
            Value::String(text) if text.trim().is_empty() => Self::Object(Map::new()),
            Value::String(text) => match serde_json::from_str(text.trim()) {
                Ok(Value::Object(object)) => Self::Object(object),
                _ => Self::Incomplete(text),
            },
            other => Self::Incomplete(serde_json::to_string(&other).map_err(|_| {
                ChatError::InvalidMessages {
                    reason: "invalid assistant tool arguments",
                }
            })?),
        })
    }
}

impl fmt::Debug for CallArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Object(_) => "Object",
            Self::Incomplete(_) => "Incomplete",
        })
    }
}

/// A previous assistant call in its original position within that turn.
#[derive(Clone, PartialEq, Eq)]
pub struct HistoryCall {
    /// Binding to a result. Some historical calls have no ID.
    pub id: Option<String>,
    /// The function selected on that turn.
    pub name: String,
    /// Historical arguments, independent of the current request's tools.
    pub arguments: CallArguments,
}

impl fmt::Debug for HistoryCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HistoryCall")
            .field("has_id", &self.id.is_some())
            .field("arguments", &self.arguments)
            .finish_non_exhaustive()
    }
}
