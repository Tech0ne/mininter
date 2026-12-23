# The #[api] Macro

The `#[api]` proc macro generates all the boilerplate for exposing Rust functions to MiniScript.

```rust
use mininter::api;

#[api]
fn greet(name: String) -> String {
    format!("Hello, {}!", name)
}

#[api]
fn add(a: f64, b: f64) -> f64 {
    a + b
}

// Register with the VM
vm.register_api(greet_api());
vm.register_api(add_api());
```

The macro:
1. Generates a `{name}_api()` function returning an `ApiFunction`
2. Automatically converts arguments using `FromValue`
3. Automatically converts return values using `IntoValue`
4. Handles argument count validation

## Supported Types

| Rust Type | MiniScript Type |
|-----------|----------------|
| `f64` | `number` |
| `String` | `string` |
| `bool` | `bool` |
| `Vec<Value>` | `list` |
| `HashMap<String, Value>` | `map` |
| `Value` | any (pass-through) |
| `Option<T>` | `T` or `null` |
| `()` | `null` |
