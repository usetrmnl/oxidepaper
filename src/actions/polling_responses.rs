use roxmltree::{Document, Node, ParsingOptions};
use serde_json::{Map, Value, json};

/// The data a polling response gives the recipe, read by its content type as TRMNL reads it: XML and RSS as
/// nested objects, CSV as rows, text as JSON when it is JSON and otherwise as a string, and anything else as JSON.
pub fn data(content_type: Option<&str>, body: &str) -> Value {
    let media_type = content_type
        .and_then(|content_type| content_type.split(';').next())
        .map(|media_type| media_type.trim().to_ascii_lowercase())
        .unwrap_or_default();

    match media_type.as_str() {
        xml_type if xml_type.contains("xml") => xml(body),
        "text/csv" => csv(body),
        "text/plain" | "text/html" | "text/markdown" | "text/x-markdown" => {
            serde_json::from_str(body).unwrap_or_else(|_| json!({ "data": body }))
        }
        _ => serde_json::from_str(body).unwrap_or_else(|_| Value::Object(Map::new())),
    }
}

const CONTENT_KEY: &str = "__content__";

/// Deeper documents are refused, so a hostile feed can't exhaust the stack.
const MAX_XML_DEPTH: usize = 100;

/// Converts XML as TRMNL does with Rails' `Hash.from_xml` and its REXML backend, as larapaper mirrors it: element
/// names lose their namespace prefix while attribute names keep theirs, attributes become keys, text (CDATA
/// included) becomes the value, repeated elements become arrays, empty elements become null, `type` attributes cast
/// their text, and dashes in names become underscores.
fn xml(body: &str) -> Value {
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let Ok(document) = Document::parse_with_options(body, options) else {
        return json!({ "error": "Failed to parse XML response" });
    };
    let root = document.root_element();
    let Some(collapsed) = collapse(root, MAX_XML_DEPTH) else {
        return json!({ "error": "Failed to parse XML response" });
    };

    json!({ undasherize(root.tag_name().name()): normalize(Value::Object(collapsed)) })
}

/// Mirrors `XmlMini_REXML#collapse`: the attributes, then the child elements, then the text.
fn collapse(element: Node, depth: usize) -> Option<Map<String, Value>> {
    let depth = depth.checked_sub(1)?;
    let mut hash = Map::new();
    for attribute in element.attributes() {
        let name = match attribute
            .namespace()
            .and_then(|namespace| element.lookup_prefix(namespace))
        {
            Some(prefix) if !prefix.is_empty() => format!("{prefix}:{}", attribute.name()),
            _ => attribute.name().to_owned(),
        };
        hash.insert(name, Value::String(attribute.value().to_owned()));
    }

    let (mut has_elements, mut has_text, mut text) = (false, false, String::new());
    for child in element.children() {
        if child.is_element() {
            has_elements = true;
            merge(
                &mut hash,
                child.tag_name().name(),
                Value::Object(collapse(child, depth)?),
            );
        } else if let Some(content) = child.text().filter(|_| child.is_text()) {
            has_text = true;
            text.push_str(content);
        }
    }
    if if has_elements {
        !text.trim().is_empty()
    } else {
        has_text
    } {
        merge(&mut hash, CONTENT_KEY, Value::String(text));
    }

    Some(hash)
}

/// A repeated name collects its values into an array.
fn merge(hash: &mut Map<String, Value>, key: &str, value: Value) {
    match hash.get_mut(key) {
        Some(Value::Array(values)) if !values.is_empty() => values.push(value),
        Some(existing) => *existing = Value::Array(vec![existing.take(), value]),
        None => {
            hash.insert(key.to_owned(), value);
        }
    }
}

/// Mirrors `ActiveSupport::XMLConverter#deep_to_h`.
fn normalize(value: Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(normalize).collect()),
        Value::Object(hash) => normalize_hash(hash),
        value => value,
    }
}

/// Mirrors `ActiveSupport::XMLConverter#process_hash`.
fn normalize_hash(hash: Map<String, Value>) -> Value {
    let hash: Map<String, Value> = hash
        .into_iter()
        .map(|(key, value)| (undasherize(&key), value))
        .collect();
    let kind = hash.get("type").and_then(Value::as_str);
    let is_nil = hash.get("nil").and_then(Value::as_str) == Some("true");

    if kind == Some("array") {
        return typed_array(hash);
    }
    if let Some(content) = hash.get(CONTENT_KEY).and_then(Value::as_str)
        && (hash.len() == 1 || !content.trim().is_empty())
    {
        return cast(content, kind);
    }
    if kind == Some("string") && !is_nil {
        return Value::String(String::new());
    }
    if hash.is_empty() || is_nil || (kind.is_some() && hash.len() == 1) {
        return Value::Null;
    }

    Value::Object(hash.into_iter().map(|(key, value)| (key, normalize(value))).collect())
}

/// An element with `type="array"` becomes an array of its child elements.
fn typed_array(mut hash: Map<String, Value>) -> Value {
    if hash.get(CONTENT_KEY).and_then(Value::as_str) == Some("") {
        return Value::Array(Vec::new());
    }
    let Some(key) = hash
        .iter()
        .find(|(_, value)| !value.is_string())
        .map(|(key, _)| key.clone())
    else {
        return Value::Array(Vec::new());
    };

    match hash.remove(&key) {
        Some(Value::Array(entries)) => Value::Array(entries.into_iter().map(normalize).collect()),
        Some(entry) => Value::Array(vec![normalize(entry)]),
        None => Value::Array(Vec::new()),
    }
}

/// The casts of `ActiveSupport::XmlMini::PARSING` that map onto JSON values.
fn cast(content: &str, kind: Option<&str>) -> Value {
    let number = |content: &str| -> String {
        let content = content.trim();
        let sign = usize::from(content.starts_with(['-', '+']));
        let digits = content[sign..]
            .find(|c: char| !c.is_ascii_digit())
            .map_or(content.len(), |end| end + sign);
        content[..digits].to_owned()
    };

    match kind {
        Some("integer") => Value::from(number(content).parse::<i64>().unwrap_or(0)),
        Some("float" | "decimal") => Value::from(content.trim().parse::<f64>().unwrap_or(0.0)),
        Some("boolean") => Value::Bool(matches!(content.trim(), "1" | "true")),
        _ => Value::String(content.to_owned()),
    }
}

fn undasherize(name: &str) -> String {
    name.replace('-', "_")
}

fn csv(body: &str) -> Value {
    let rows: Result<Vec<Value>, _> = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(body.as_bytes())
        .records()
        .map(|record| record.map(|record| record.iter().map(Value::from).collect()))
        .collect();

    match rows {
        Ok(rows) => json!({ "data": rows }),
        Err(_) => Value::Object(Map::new()),
    }
}
