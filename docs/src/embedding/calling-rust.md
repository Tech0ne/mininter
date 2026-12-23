# Calling Rust from MiniScript

There are two ways to expose Rust functions to MiniScript:

## 1. Manual Registration

```rust
use miniscript::{Value, RuntimeError};
use miniscript::runtime::value::NativeFunction;
use std::rc::Rc;

vm.set_global("my_func", Value::NativeFunction(Rc::new(NativeFunction {
    name: "my_func".into(),
    func: Rc::new(|args: &[Value]| -> Result<Value, RuntimeError> {
        let name = match &args[0] {
            Value::String(s) => s.as_str(),
            _ => return Err(RuntimeError::Custom("expected string".into())),
        };
        Ok(Value::String(Rc::new(format!("Hello, {}!", name))))
    }),
    max_args: 1,
})));
```

## 2. The `#[api]` Macro (recommended)

See [The #\[api\] Macro](./api-macro.md) for the ergonomic way.
