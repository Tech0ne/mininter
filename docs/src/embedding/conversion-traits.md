# FromValue & IntoValue

These traits handle conversion between Rust types and MiniScript `Value`.

## FromValue

```rust
pub trait FromValue: Sized {
    fn from_value(value: &Value) -> Result<Self, RuntimeError>;
}
```

Implementations:
- `f64` ← `Value::Number`
- `String` ← `Value::String`
- `bool` ← `Value::Number` (0 = false, nonzero = true)
- `Value` ← any (identity)

## IntoValue

```rust
pub trait IntoValue {
    fn into_value(self) -> Value;
}
```

Implementations:
- `f64` → `Value::Number`
- `String` → `Value::String`
- `bool` → `Value::Number(0/1)`
- `()` → `Value::Null`
- `Value` → identity

## Example

```rust
let val = Value::Number(42.0);
let n: f64 = f64::from_value(&val)?;    // 42.0
let back: Value = n.into_value();         // Value::Number(42.0)
```
