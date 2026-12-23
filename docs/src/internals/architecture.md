# Architecture

MinInter follows a classic bytecode compiler + stack-based VM architecture, inspired by [Crafting Interpreters](https://craftinginterpreters.com).

```
Source → Lexer → Parser → Compiler → Bytecode → VM
 .ms     tokens    AST     opcodes     Chunk    execution
```

## Components

### Lexer (`src/lexer/`)
Iterator-based tokenizer. Produces tokens one at a time via `next_token()`.

### Parser (`src/parser/`)
Recursive descent parser consuming directly from the lexer with two-token lookahead. Produces an AST (`Vec<Stmt>`).

### Compiler (`src/compiler/`)
Walks the AST and emits bytecode into a `Chunk`. Handles local variable resolution, closure upvalues, and scope tracking.

### VM (`src/runtime/`)
Stack-based virtual machine. Executes bytecode instructions, manages call frames, globals, and the prototype system.

### Config (`src/config.rs`)
Syntax configuration — functions that return `TokenKind` values for block delimiters, making the syntax configurable without changing the parser.

## Directory Layout

```
src/
├── main.rs              # Entry point, REPL
├── lib.rs               # Module declarations
├── config.rs            # Syntax configuration
├── error.rs             # Error types
├── stdlib.rs            # Built-in global functions
├── lexer/
│   ├── mod.rs           # Iterator-based lexer
│   └── token.rs         # TokenKind enum, keywords
├── parser/
│   ├── mod.rs           # Recursive descent parser
│   └── ast.rs           # AST node types
├── runtime/
│   ├── mod.rs           # Re-exports
│   ├── value.rs         # Value enum, NativeFunction
│   ├── vm.rs            # VM execution engine
│   └── intrinsics.rs    # Built-in prototypes (string/list/map)
└── compiler/
    ├── mod.rs           # AST → bytecode compiler
    └── chunk.rs         # Bytecode chunk, opcodes
```
