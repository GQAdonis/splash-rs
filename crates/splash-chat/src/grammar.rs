//! Qwen tool and answer grammars. Template delimiters are token terminals,
//! while function and parameter names are escaped text literals.

use std::collections::HashSet;

use llguidance::api::{GrammarInit, GrammarWithLexer, ParserLimits, TopLevelGrammar};
use serde_json::{Map, Value};

use crate::schema::{invalid_response, invalid_tool, strict_tool, visit};
use crate::tools::is_tag_name;
use crate::{ChatError, ToolPolicy};

const WHITESPACE: &str = r"[ \t\n\r]{0,64}";
const NAME: &str = r"/[^<> \t\n\r]([^<>\n\r]{0,254}[^<> \t\n\r])?/";
const VALUE_CLOSE: &str = "\n</parameter>\n";
const FRAMED_BYTES: usize = 16 * 1024 * 1024;

fn accepts(grammar: TopLevelGrammar) -> bool {
    let limits = ParserLimits { verbose_errors: false, ..ParserLimits::default() };
    GrammarInit::Serialized(grammar).validate(None, limits).into_error().is_none()
}

pub(crate) fn supports_pattern(expression: &str) -> bool {
    // A terminal backslash must not be consumed by the regex rewriter.
    let escapes = expression.bytes().rev().take_while(|&b| b == b'\\').count();
    if !escapes.is_multiple_of(2) {
        return false;
    }
    let mut fields = Map::new();
    fields.insert("type".into(), Value::from("string"));
    fields.insert("pattern".into(), Value::from(expression));
    accepts(TopLevelGrammar::from_json_schema(Value::Object(fields)))
}

fn json(mut value: Value) -> Result<String, ChatError> {
    if value == Value::Bool(true) {
        value = Value::Object(Map::new());
    }
    if let Value::Object(fields) = &mut value {
        let mut options = Map::new();
        options.insert("lenient".into(), Value::Bool(true));
        options.insert("whitespace_pattern".into(), Value::from(WHITESPACE));
        fields.insert("x-guidance".into(), Value::Object(options));
    }
    let schema = serde_json::to_string(&value).map_err(|_| invalid_response())?;
    Ok(format!("%json {schema}"))
}

fn part(name: &str, rules: String) -> GrammarWithLexer {
    let mut grammar = GrammarWithLexer::from_lark(rules);
    grammar.name = Some(name.to_owned());
    grammar
}

pub(crate) fn compile(
    tools: &ToolPolicy,
    schema: Option<&Value>,
    thinking: bool,
) -> Result<TopLevelGrammar, ChatError> {
    let mut side = Vec::new();
    let mut names = Vec::new();
    let mut rules = Vec::new();
    let mut free = false;
    let mut budget = FRAMED_BYTES;
    let allowed: HashSet<_> = tools.allowed().map(|tool| tool.name()).collect();
    for tool in tools.declarations() {
        // Check every strict declaration, even if selection hides the tool.
        let strict = tool.strict().then(|| strict_tool(tool.parameters())).transpose()?;
        if !allowed.contains(tool.name()) {
            continue;
        }
        let index = names.len();
        let arguments = if let Some(root) = strict {
            let name = format!("arguments_{index}");
            side.push(part(&name, arguments(&root, &mut budget)?));
            name
        } else {
            if !free {
                side.push(part("free_arguments", free_arguments()));
                free = true;
            }
            String::from("free_arguments")
        };
        let opening = literal(&format!("\n<function={}>\n", tool.name()))?;
        let rule = format!("call_{index}");
        rules.push(format!(
            r#"{rule}: <tool_call> {opening} @{arguments} "</function>\n" </tool_call>"#
        ));
        names.push(rule);
    }
    let has_tools = !tools.declarations().is_empty();
    let body = if !has_tools {
        json(schema.ok_or_else(invalid_response)?.clone())?
    } else {
        if let Some(schema) = schema
            && !tools.required()
        {
            rules.push(format!("answer: {} WS", json(schema.clone())?));
        }
        tool_body(tools, &names, schema.is_some())
    };
    let think = if thinking { "think " } else { "" };
    if thinking {
        rules.push("think: TEXT <[248069]> WS".into());
    }
    if has_tools || thinking {
        let tags = if has_tools { r"<tool_call>|<\/think>" } else { r"<\/think>" };
        rules.push(format!("TEXT: /(?s:.*)/ & ~/(?s:.*)({tags})(?s:.*)/"));
    }
    rules.push(format!("WS: /{WHITESPACE}/"));
    let main = format!("%llguidance {{}}\nstart: {think}{body}\n{}\n", rules.join("\n"));
    side.insert(0, part("tool_output", main));
    let grammar = TopLevelGrammar { grammars: side, max_tokens: None };
    // This pass detects structural errors before dispatch. The actual
    // tokenizer is supplied when the request obtains a matcher.
    if !accepts(grammar.clone()) {
        return Err(if schema.is_some() { invalid_response() } else { invalid_tool() });
    }
    Ok(grammar)
}

fn tool_body(tools: &ToolPolicy, names: &[String], structured: bool) -> String {
    if names.is_empty() {
        return String::from(if structured { "answer" } else { "TEXT" });
    }
    let call = format!("({})", names.join(" | "));
    if tools.required() || structured {
        let calls = if tools.parallel() {
            format!("{call} (TEXT {call})* TEXT")
        } else {
            format!("{call} WS")
        };
        if tools.required() { calls } else { format!("(({calls}) | answer)") }
    } else if tools.parallel() {
        format!("(TEXT {call})* TEXT")
    } else {
        format!("TEXT ({call} WS)?")
    }
}

fn literal(text: &str) -> Result<String, ChatError> {
    serde_json::to_string(text).map_err(|_| invalid_tool())
}

fn free_arguments() -> String {
    format!(
        r#"%llguidance {{}}
start: parameter*
parameter: "<parameter=" NAME ">\n" value
value[suffix="\n</parameter>\n"]: /(?s:.*)/
NAME: {NAME}
"#
    )
}

fn target<'a>(root: &'a Value, mut node: &'a Value) -> Result<&'a Value, ChatError> {
    for _ in 0..64 {
        let Some(reference) = node.get("$ref").and_then(Value::as_str) else {
            return Ok(node);
        };
        node = reference.strip_prefix('#')
            .and_then(|pointer| root.pointer(pointer))
            .ok_or_else(invalid_tool)?;
    }
    Err(invalid_tool())
}

fn arguments(root: &Value, budget: &mut usize) -> Result<String, ChatError> {
    let schema = target(root, root)?;
    // XML generation here supports a declared object shape. A choice among
    // whole objects cannot safely be projected as an empty parameter list.
    if ["anyOf", "allOf", "enum", "const"].iter().any(|key| schema.get(*key).is_some()) {
        return Err(invalid_tool());
    }
    let object = match schema.get("type") {
        None => schema.as_bool() != Some(false),
        Some(Value::Array(types)) => types.iter().any(|v| v.as_str() == Some("object")),
        Some(ty) => ty.as_str() == Some("object"),
    };
    if !object {
        return Err(invalid_tool());
    }
    let empty = Map::new();
    let fields = schema.get("properties").and_then(Value::as_object).unwrap_or(&empty);
    let required: HashSet<_> = schema.get("required").and_then(Value::as_array)
        .into_iter().flatten().filter_map(Value::as_str).collect();
    let additional = schema.get("additionalProperties").unwrap_or(&Value::Bool(false));
    let mut rules = Vec::new();
    let mut sequence = Vec::new();
    let mut declared = Vec::new();
    let mut parameters: Vec<_> = fields.iter().map(|(k, v)| (k.as_str(), v)).collect();
    if let Some(Value::Array(keys)) = schema.get("required") {
        parameters.extend(keys.iter().filter_map(Value::as_str)
            .filter(|key| !fields.contains_key(*key)).map(|key| (key, additional)));
    }
    for (index, (name, value)) in parameters.into_iter().enumerate() {
        if !is_tag_name(name) && value.as_bool() != Some(false) {
            return Err(invalid_tool());
        }
        let rule = format!("parameter_{index}");
        let key = literal(name)?;
        let mandatory = required.contains(name);
        if let Some(production) = parameter(root, value, &rule, &key, budget)? {
            rules.push(production);
            sequence.push(if mandatory { rule } else { format!("{rule}?") });
        } else if mandatory {
            return Err(invalid_tool());
        }
        declared.push(key);
    }
    if let Some(extra) = parameter(root, additional, "extra", "EXTRA_NAME", budget)? {
        let exclude = if declared.is_empty() {
            String::new()
        } else {
            format!(" & ~({})", declared.join(" | "))
        };
        rules.push(format!("EXTRA_NAME: {NAME}{exclude}"));
        rules.push(extra);
        sequence.push("extra*".into());
    }
    Ok(format!("%llguidance {{}}\nstart: {}\n{}\n", sequence.join(" "), rules.join("\n")))
}

fn parameter(
    root: &Value,
    schema: &Value,
    rule: &str,
    key: &str,
    budget: &mut usize,
) -> Result<Option<String>, ChatError> {
    let value = target(root, schema)?;
    if value.as_bool() == Some(false) {
        return Ok(None);
    }
    charge(value, budget)?;
    let prefix = format!(r#"{rule}: "<parameter=" {key} ">\n""#);
    let mut choices = Vec::new();
    let mut extra_rules = String::new();
    let mut structured = Vec::new();
    let members = value.get("anyOf").and_then(Value::as_array);
    for member in members.map_or_else(|| std::slice::from_ref(value), Vec::as_slice) {
        let resolved = target(root, member)?;
        if !std::ptr::eq(member, resolved) {
            charge(resolved, budget)?;
        }
        if resolved.as_bool() == Some(false) {
            continue;
        }
        if let Some(texts) = literals(resolved)? {
            for text in texts {
                if text.contains(VALUE_CLOSE) {
                    return Err(invalid_tool());
                }
                if text.is_empty() {
                    if extra_rules.is_empty() {
                        extra_rules = format!("{rule}_empty:\n");
                        choices.push(format!("{rule}_empty"));
                    }
                } else {
                    choices.push(literal(&text)?);
                }
            }
        } else if includes_string(resolved) {
            let close = literal(VALUE_CLOSE)?;
            return Ok(Some(format!(
                "{prefix} {rule}_value\n{rule}_value[suffix={close}]: /(?s:.*)/"
            )));
        } else {
            structured.push(member);
        }
    }
    if !structured.is_empty() {
        let mut part = value.clone();
        if members.is_some() {
            let branches = Value::Array(structured.into_iter().cloned().collect());
            part.as_object_mut().ok_or_else(invalid_tool)?.insert("anyOf".into(), branches);
        }
        choices.push(json(frame(root, part, budget)?)?);
    }
    if choices.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!("{extra_rules}{prefix} ({}) {}", choices.join(" | "), literal(VALUE_CLOSE)?)))
}

fn includes_string(value: &Value) -> bool {
    match value.get("type") {
        None => true,
        Some(Value::Array(types)) => types.iter().any(|v| v.as_str() == Some("string")),
        Some(kind) => kind.as_str() == Some("string"),
    }
}

fn literals(schema: &Value) -> Result<Option<Vec<String>>, ChatError> {
    let values = if let Some(value) = schema.get("const") {
        std::slice::from_ref(value)
    } else if let Some(Value::Array(values)) = schema.get("enum") {
        values.as_slice()
    } else {
        return Ok(match schema.get("type").and_then(Value::as_str) {
            Some("boolean") => Some(vec!["true".into(), "false".into()]),
            Some("null") => Some(vec!["null".into()]),
            _ => None,
        });
    };
    values.iter().map(|value| match value {
        Value::String(text) => Ok(text.clone()),
        _ => serde_json::to_string(value).map_err(|_| invalid_tool()),
    }).collect::<Result<Vec<_>, _>>().map(Some)
}

fn charge(value: &Value, budget: &mut usize) -> Result<(), ChatError> {
    let bytes = serde_json::to_string(value).map_err(|_| invalid_tool())?.len();
    *budget = budget.checked_sub(bytes).ok_or_else(invalid_tool)?;
    Ok(())
}

// Each %json block has an independent reference root. Rebase its pointers
// into a private copy of the parameter document only when needed.
fn frame(root: &Value, mut part: Value, budget: &mut usize) -> Result<Value, ChatError> {
    let mut name = String::from("__splash_root");
    while [root, &part].iter().any(|v| v.get("$defs").and_then(|defs| defs.get(&name)).is_some()) {
        name.push('_');
    }
    let prefix = format!("#/$defs/{name}");
    if rebase(&mut part, &prefix)? {
        charge(root, budget)?;
        let mut document = root.clone();
        rebase(&mut document, &prefix)?;
        let defs = part.as_object_mut().ok_or_else(invalid_tool)?
            .entry("$defs").or_insert(Value::Object(Map::new()));
        defs.as_object_mut().ok_or_else(invalid_tool)?.insert(name, document);
    }
    Ok(part)
}

fn rebase(value: &mut Value, prefix: &str) -> Result<bool, ChatError> {
    let mut needed = false;
    visit(value, &mut |fields| {
        if let Some(Value::String(reference)) = fields.get_mut("$ref") {
            let path = reference.strip_prefix('#').ok_or_else(invalid_tool)?;
            if !path.is_empty() && !path.starts_with('/') {
                return Err(invalid_tool());
            }
            *reference = format!("{prefix}{path}");
            needed = true;
        }
        Ok(())
    })?;
    Ok(needed)
}
