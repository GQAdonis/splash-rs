//! The model's chat template, compiled once and rendered per request.
//!
//! The template file is used as written. Two things it needs that the template
//! engine does not have are supplied here: transformers' `{% generation %}`
//! block, which the engine would refuse as an unknown statement, is read as a
//! comment that keeps the tag's whitespace control (upstream parses it as a
//! plain scope); and Python's `dict.get`, which the template calls on
//! messages, is answered by an unknown-method callback.

use minijinja::syntax::SyntaxConfig;
use minijinja::value::ValueKind;
use minijinja::{AutoEscape, Environment, Error, ErrorKind, State, Value};

use crate::error::ChatError;

const TEMPLATE_NAME: &str = "chat_template";

/// One message as the template reads it.
pub(crate) struct Turn {
    /// The role's name.
    pub(crate) role: &'static str,
    /// The message's text.
    pub(crate) content: String,
}

/// A compiled chat template.
pub(crate) struct ChatTemplate {
    environment: Environment<'static>,
}

// Request workers share the compiled template across threads.
const _: fn() = || {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<ChatTemplate>();
};

impl ChatTemplate {
    /// Compiles `source`, the text of `chat_template.jinja`.
    pub(crate) fn compile(source: &str) -> Result<Self, ChatError> {
        if source.trim().is_empty() {
            return Err(ChatError::TemplateContract {
                reason: "the chat template is empty",
            });
        }
        let mut environment = Environment::new();
        // transformers renders chat templates with these two switches on.
        let syntax = SyntaxConfig::builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .build()
            .map_err(|error| syntax_error(&error))?;
        environment.set_syntax(syntax);
        environment.set_auto_escape_callback(|_| AutoEscape::None);
        environment.set_debug(false);
        environment.add_filter("tojson", crate::template_json::to_json);
        environment.add_function("raise_exception", raise_exception);
        environment.set_unknown_method_callback(python_method);
        environment
            .add_template_owned(TEMPLATE_NAME, generation_blocks_as_comments(source))
            .map_err(|error| syntax_error(&error))?;
        Ok(Self { environment })
    }

    /// Text-only input used by the generation prefix probes and text hosts.
    pub(crate) fn render(
        &self,
        turns: &[Turn],
        add_generation_prompt: bool,
        enable_thinking: bool,
    ) -> Result<String, ChatError> {
        let messages: Value = turns
            .iter()
            .map(|turn| {
                Value::from_pairs([
                    ("role", Value::from(turn.role)),
                    ("content", Value::from(turn.content.as_str())),
                ])
            })
            .collect();
        let context = Value::from_pairs([
            ("messages", messages),
            ("add_generation_prompt", Value::from(add_generation_prompt)),
            ("enable_thinking", Value::from(enable_thinking)),
        ]);
        self.render_context(context)
    }

    pub(crate) fn render_context(&self, context: Value) -> Result<String, ChatError> {
        let template = self
            .environment
            .get_template(TEMPLATE_NAME)
            .map_err(|error| render_error(&error))?;
        template
            .render(context)
            .map_err(|error| render_error(&error))
    }
}

/// The template's `raise_exception(message)`: fails the render. The message
/// may quote the request, so [`render_error`] drops it.
fn raise_exception(message: String) -> Result<Value, Error> {
    Err(Error::new(ErrorKind::InvalidOperation, message))
}

/// Python methods the template calls that the engine lacks. The Qwen4
/// template calls one: `mapping.get(key[, default])`.
fn python_method(
    _state: &mut State<'_, '_>,
    value: &Value,
    method: &str,
    arguments: &[Value],
) -> Result<Value, Error> {
    if method != "get" || value.kind() != ValueKind::Map {
        return Err(Error::from(ErrorKind::UnknownMethod));
    }
    let (key, default) = match arguments {
        [key] => (key, None),
        [key, default] => (key, Some(default)),
        [] => return Err(Error::from(ErrorKind::MissingArgument)),
        _ => return Err(Error::from(ErrorKind::TooManyArguments)),
    };
    let found = value.get_item(key)?;
    if found.is_undefined() {
        Ok(default.cloned().unwrap_or_else(|| Value::from(())))
    } else {
        Ok(found)
    }
}

/// `source` with each `{% generation %}` and `{% endgeneration %}` tag turned
/// into a comment that keeps the tag's whitespace control, so the block's body
/// renders in place.
fn generation_blocks_as_comments(source: &str) -> String {
    let mut rewritten = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("{%") {
        let (before, tag) = rest.split_at(start);
        rewritten.push_str(before);
        match generation_tag_length(tag) {
            Some(length) => {
                rewritten.push_str("{#");
                rewritten.push_str(&tag[2..length - 2]);
                rewritten.push_str("#}");
                rest = &tag[length..];
            }
            None => {
                rewritten.push_str("{%");
                rest = &tag[2..];
            }
        }
    }
    rewritten.push_str(rest);
    rewritten
}

/// The length of the block tag `tag` starts with, if it is a generation tag.
fn generation_tag_length(tag: &str) -> Option<usize> {
    // The search starts after the opening marker, so "{%}" is not a tag.
    let end = tag.get(2..)?.find("%}")? + 4;
    let inner = &tag[2..end - 2];
    let inner = inner.strip_prefix(['-', '+']).unwrap_or(inner);
    let inner = inner.strip_suffix(['-', '+']).unwrap_or(inner);
    matches!(inner.trim(), "generation" | "endgeneration").then_some(end)
}

fn syntax_error(error: &Error) -> ChatError {
    ChatError::TemplateSyntax {
        kind: error.kind().to_string(),
        line: error.line().unwrap_or(0),
    }
}

fn render_error(error: &Error) -> ChatError {
    ChatError::TemplateRender {
        kind: error.kind().to_string(),
        line: error.line().unwrap_or(0),
    }
}
