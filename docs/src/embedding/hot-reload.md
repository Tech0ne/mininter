# Hot Reload

> **Status: Planned**

Watch script files for changes and automatically reload modules.

```rust
// Watch a module file
host.watch("ai", Path::new("mods/ai.ms"))?;

// Get notified on reload
host.on("reload", |args| {
    let module_name = String::from_value(&args[0]).unwrap();
    println!("Module {} reloaded", module_name);
});
```

## How It Works

1. A file watcher (via `notify` crate) monitors the file
2. On change: lex → parse → compile the file
3. Execute in a fresh context with shared globals
4. Atomically replace the module's map in globals
5. Emit a `"reload"` event

Existing references to the old module map will still work but see stale data. New lookups via `host.call_on("ai", ...)` use the updated module.
