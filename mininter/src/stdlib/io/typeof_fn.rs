use std::sync::Arc;

use crate::{RuntimeError, Value};

pub fn typeof_fn(args: &[Value]) -> Result<Value, RuntimeError> {
    Ok(Value::String(Arc::new(
        match args.first().unwrap_or(&Value::Null) {
            Value::Null => "null",
            Value::Map(_) => "map",
            Value::Bool(_) => "bool",
            Value::String(_) => "string",
            Value::List(_) => "list",
            Value::Number(_) => "number",
            Value::Function(_)
            | Value::BoundMethod {
                func: _,
                self_val: _,
            }
            | Value::NativeFunction(_)
            | Value::Closure(_) => "function",
        }
        .to_string(),
    )))
}
