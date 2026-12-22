//! Derive the schema from the same types used to decode responses. Strict chat
//! endpoints require all properties, including explicit nulls for optional values.
use crate::{Error, provider::Provider};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn strict(v: &mut Value) {
    if let Some(obj) = v.as_object_mut() {
        obj.remove("default");
        obj.remove("$schema");
        if let Some(props) = obj.get("properties").and_then(Value::as_object) {
            let required: Vec<_> = props.keys().cloned().collect();
            obj.insert("required".into(), json!(required));
            obj.insert("additionalProperties".into(), json!(false));
        }
        for child in obj.values_mut() {
            strict(child);
        }
    } else if let Some(items) = v.as_array_mut() {
        for child in items {
            strict(child);
        }
    }
}

pub fn request<T: JsonSchema>(model: &str, instructions: &str, content: &Value) -> Value {
    let mut schema = schemars::schema_for!(T).to_value();
    strict(&mut schema);
    json!({"model":model,"messages":[
        {"role":"system","content":format!("{}\n{}",include_str!("../prompts/system.md"),instructions)},
        {"role":"user","content":content.to_string()}],
        "response_format":{"type":"json_schema","json_schema":{"name":"result","strict":true,"schema":schema}}})
}

pub async fn ask<T: JsonSchema + DeserializeOwned>(
    provider: &impl Provider,
    body: Value,
    valid: impl Fn(&T) -> bool,
) -> Result<T, Error> {
    let validator = jsonschema::validator_for(&body["response_format"]["json_schema"]["schema"])
        .map_err(|_| Error::Schema)?;
    for _ in 0..2 {
        let raw = provider.complete(body.clone()).await?;
        if let Ok(value) = serde_json::from_str::<Value>(&raw)
            && validator.is_valid(&value)
            && let Ok(decoded) = serde_json::from_str::<T>(&raw)
            && valid(&decoded)
        {
            return Ok(decoded);
        }
    }
    Err(Error::Schema)
}
