# ScriptHost API

> **Status: Planned** — see [DESIGN.md](../internals/architecture.md) for the full design.

`ScriptHost` is the high-level, thread-safe wrapper for embedding MiniScript:

```rust
use miniscript::ScriptHost;

let host = ScriptHost::new();

// Load and execute scripts
host.exec("x = 42")?;
host.load_file("game.ms")?;

// Access globals
let val = host.get_global("x");       // Some(Value::Number(42))
let fns = host.list_functions();       // ["greet", "update", ...]

// Call MiniScript functions from Rust
let result = host.call("greet", &[Value::from("World")])?;

// Register Rust functions
host.register("double", |args| {
    let n = f64::from_value(&args[0])?;
    Ok(Value::Number(n * 2.0))
});

// Events
host.on("damage", |args| { /* handle */ });
host.emit("player_moved", &[Value::Number(x), Value::Number(y)]);

// Hot reload
host.watch("ai", Path::new("mods/ai.ms"))?;

// Execution limits
host.set_instruction_limit(1_000_000);
```
