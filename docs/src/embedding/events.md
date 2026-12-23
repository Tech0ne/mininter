# Events

> **Status: Planned**

The event system allows bidirectional communication between Rust and MiniScript.

## From Rust

```rust
// Register a handler
host.on("player_hit", |args| {
    let damage = f64::from_value(&args[0]).unwrap();
    println!("Player took {} damage", damage);
});

// Fire an event
host.emit("game_started", &[]);
```

## From MiniScript

```miniscript
// Register a handler
on "game_started", function
    print "Game has started!"
end function

// Fire an event
emit "player_hit", 25
```
