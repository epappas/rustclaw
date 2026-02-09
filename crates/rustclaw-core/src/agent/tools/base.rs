use async_trait::async_trait;
use serde_json::Value;

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> Value;
    async fn execute(&self, params: Value) -> String;

    fn validate_params(&self, params: &Value) -> Vec<String> {
        let schema = self.parameters();
        if schema.get("type").and_then(|v| v.as_str()) != Some("object") {
            return vec!["Schema must be object type".to_string()];
        }
        validate_value(params, &schema, "parameter")
    }

    fn to_schema(&self) -> Value {
        serde_json::json!({
            "type": "function",
            "function": {
                "name": self.name(),
                "description": self.description(),
                "parameters": self.parameters(),
            }
        })
    }
}

fn validate_value(val: &Value, schema: &Value, path: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let t = schema.get("type").and_then(|v| v.as_str()).unwrap_or("object");

    if !matches_type(val, t) {
        errors.push(format!("{path} should be {t}"));
        return errors;
    }

    if let Some(enum_vals) = schema.get("enum").and_then(|v| v.as_array()) {
        if !enum_vals.contains(val) {
            errors.push(format!("{path} must be one of {enum_vals:?}"));
        }
    }

    match t {
        "string" => {
            if let Some(min_len) = schema.get("minLength").and_then(|v| v.as_u64()) {
                if val.as_str().map(|s| s.len() as u64).unwrap_or(0) < min_len {
                    errors.push(format!("{path} must be at least {min_len} chars"));
                }
            }
            if let Some(max_len) = schema.get("maxLength").and_then(|v| v.as_u64()) {
                if val.as_str().map(|s| s.len() as u64).unwrap_or(0) > max_len {
                    errors.push(format!("{path} must be at most {max_len} chars"));
                }
            }
        }
        "integer" | "number" => {
            let num = val.as_f64().unwrap_or(0.0);
            if let Some(min) = schema.get("minimum").and_then(|v| v.as_f64()) {
                if num < min {
                    errors.push(format!("{path} must be >= {min}"));
                }
            }
            if let Some(max) = schema.get("maximum").and_then(|v| v.as_f64()) {
                if num > max {
                    errors.push(format!("{path} must be <= {max}"));
                }
            }
        }
        "object" => {
            let obj = val.as_object().cloned().unwrap_or_default();
            let props = schema.get("properties").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let required = schema.get("required").and_then(|v| v.as_array()).cloned().unwrap_or_default();
            for req in required {
                if let Some(req_key) = req.as_str() {
                    if !obj.contains_key(req_key) {
                        errors.push(format!("missing required {}", if path.is_empty() { req_key.to_string() } else { format!("{path}.{req_key}") }));
                    }
                }
            }
            for (k, v) in obj {
                if let Some(prop_schema) = props.get(&k) {
                    let new_path = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                    errors.extend(validate_value(&v, prop_schema, &new_path));
                }
            }
        }
        "array" => {
            if let Some(items) = schema.get("items") {
                if let Some(arr) = val.as_array() {
                    for (i, item) in arr.iter().enumerate() {
                        let new_path = format!("{path}[{i}]");
                        errors.extend(validate_value(item, items, &new_path));
                    }
                }
            }
        }
        _ => {}
    }

    errors
}

fn matches_type(val: &Value, t: &str) -> bool {
    match t {
        "string" => val.is_string(),
        "integer" => val.as_i64().is_some(),
        "number" => val.as_f64().is_some(),
        "boolean" => val.is_boolean(),
        "array" => val.is_array(),
        "object" => val.is_object(),
        _ => true,
    }
}
