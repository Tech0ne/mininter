# MinInter

A Rust implementation of the [MiniScript](https://miniscript.org) language.

## What is MiniScript?

MiniScript is a simple, elegant scripting language designed to be embedded in other programs. It features:

- **Clean syntax** — easy to learn, inspired by modern scripting languages
- **Prototype-based OOP** — objects and inheritance via maps and `__isa` chains
- **First-class functions** — closures, anonymous functions, function references with `@`
- **Auto-invocation** — bare function references are called automatically (suppressed with `@`)
- **Dynamic typing** — numbers, strings, lists, maps, null, booleans

## What is MinInter

MinInter is a from-scratch Rust implementation featuring:

- **Bytecode compiler + stack-based VM** — fast execution
- **Thread-safe** — `Arc`/`RwLock` based values, safe for async/tokio
- **Embeddable** — `ScriptHost` API with `call_function`, `get_global`, events, hot reload
- **`#[api]` macro** — seamless Rust ↔ MiniScript FFI
- **Module system** — `mod name` loads external scripts
- **Configurable syntax** — swap block delimiters via `config.rs`

## Quick Example

```miniscript
// Functions
greet = function(name)
    return "Hello, " + name + "!"
end function

print greet("World")

// OOP with prototypes
Animal = {}
Animal.sound = "..."
Animal.speak = function
    print self.sound
end function

Dog = new Animal
Dog.sound = "Woof!"
Dog.speak   // prints: Woof!
```

## Embedding in Rust

```rust
use mininter::{ScriptHost, Value, api};

#[api]
fn double(x: f64) -> f64 {
    x * 2
}

fn main() {
    let host = ScriptHost::new();

    // Register a Rust function
    host.register("double", double_api()); // append "_api" to your function name

    // Run a script
    host.exec("print double(21)").unwrap(); // prints: 42

    // Call a MiniScript function from Rust
    host.exec("add = function(a, b); return a + b; end function").unwrap();
    let result = host.call("add", &[Value::Number(2.0), Value::Number(3.0)]).unwrap();
    println!("{}", result); // 5
}
```
