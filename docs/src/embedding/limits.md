# Execution Limits

Prevent runaway scripts with instruction counting.

```rust
host.set_instruction_limit(1_000_000);

match host.exec("while true; end while") {
    Err(RuntimeError::InstructionLimitExceeded) => {
        println!("Script exceeded instruction limit");
    }
    _ => {}
}
```

Each bytecode instruction increments a counter. When the counter exceeds the limit, execution stops with `RuntimeError::InstructionLimitExceeded`.

Set to `0` for unlimited execution (default).
