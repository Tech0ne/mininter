# Calling MiniScript from Rust

## Current API (VM-level)

```rust
let mut vm = Vm::new();
stdlib::register_stdlib(&mut vm);

// let's call a function from the MinInter standard library

if let Some()

// Run a script to define functions
let func = Compiler::compile_script(&stmts)?;
vm.run(func)?;

// Get a global value
if let Some(value) = vm.globals.get("myVar") {
    println!("myVar = {}", value);
}
```

## Planned API (ScriptHost)

```rust
let host = ScriptHost::new();
host.exec("add = function(a, b); return a + b; end function")?;

// Call by name
let result = host.call("add", &[Value::Number(2.0), Value::Number(3.0)])?;

// Call a module function
host.exec("mod math_utils")?;
let result = host.call_on("math_utils", "square", &[Value::Number(5.0)])?;

// List available globals/functions
for name in host.list_globals() {
    println!("{}", name);
}
```
