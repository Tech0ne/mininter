# Thread Safety

MiniScript-RS values are thread-safe via `Arc`/`RwLock`:

- `Value::String` wraps `Arc<String>`
- `Value::List` wraps `Arc<RwLock<Vec<Value>>>`
- `Value::Map` wraps `Arc<RwLock<HashMap<String, Value>>>`
- `Value::Function` wraps `Arc<Function>`
- `Value::NativeFunction` requires `Fn(...) + Send + Sync`

This means `Value` is `Send + Sync`, and can be shared across threads.

## Execution Contexts

The VM is split into shared and per-execution state:

- **SharedState** — globals, prototypes, events (behind `Arc<RwLock<...>>`)
- **ExecContext** — stack, frames, instruction counter (per-execution, no sharing)

Multiple `ExecContext` instances can run concurrently, sharing the same `SharedState`. This is how async/tokio integration works: each task gets its own `ExecContext`.

```rust
// ScriptHost is Clone + Send + Sync
let host = ScriptHost::new();

// Use from multiple tokio tasks
let h = host.clone();
tokio::spawn(async move {
    h.call("update", &[]).unwrap();
});
```
