# Embedding Overview

MiniScript-RS is designed to be embedded in Rust applications. The main entry points are:

1. **Direct VM usage** — create a `Vm`, register functions, run code
2. **ScriptHost** (planned) — high-level API with events, hot reload, execution limits

## Quick Start

```rust
use miniscript::{Vm, Value, stdlib};
use miniscript::compiler::Compiler;
use miniscript::lexer::Lexer;
use miniscript::parser::Parser;

fn main() -> Result<(), miniscript::MiniError> {
    // Compile
    let lexer = Lexer::new("print 2 + 2");
    let mut parser = Parser::new(lexer);
    let stmts = parser.parse()?;
    let function = Compiler::compile_script(&stmts)?;

    // Execute
    let mut vm = Vm::new();
    stdlib::register_stdlib(&mut vm);
    vm.run(function)?;

    Ok(())
}
```

## Pipeline

```
Source code → Lexer → Parser → Compiler → Bytecode → VM
```

Each stage is independently usable.
