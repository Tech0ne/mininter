# Compiler & Bytecode

The compiler (`src/compiler/mod.rs`) walks the AST and emits bytecode into a `Chunk`.

## Opcodes

Key opcodes (see `src/compiler/chunk.rs`):

| Opcode | Description |
|--------|-------------|
| `Constant(idx)` | Push constant from pool |
| `Pop` | Discard top of stack |
| `GetGlobal(idx)` | Push global by name |
| `SetGlobal(idx)` | Set global |
| `GetLocal(slot)` | Push local variable |
| `SetLocal(slot)` | Set local variable |
| `GetField` | Get property: pop name, pop object, push value |
| `SetField` | Set property: pop value, pop name, pop object |
| `Add`, `Sub`, `Mul`, `Div`, `Mod`, `Pow` | Arithmetic |
| `Negate`, `Not` | Unary |
| `Equal`, `NotEqual`, `Less`, `Greater`, `LessEqual`, `GreaterEqual` | Comparison |
| `Jump(offset)` | Unconditional jump |
| `JumpIfFalse(offset)` | Conditional jump |
| `Loop(offset)` | Jump backward |
| `Call(argc)` | Call function with N args |
| `Return` | Return from function |
| `MakeList(n)` | Create list from N stack values |
| `MakeMap(n)` | Create map from N key-value pairs |
| `GetIndex` | Index into list/string/map |
| `SetIndex` | Set index |
| `NewObject` | `new` operator |
| `CheckIsa` | `isa` operator |
| `ResolveCall` | Auto-invoke if top of stack is callable |
| `LoadModule` | Load and execute a module file |
| `Closure(idx)` | Create closure |
| `GetUpvalue(idx)` | Get upvalue |
| `SetUpvalue(idx)` | Set upvalue |

## Compilation

```rust
let stmts = parser.parse()?;
let function = Compiler::compile_script(&stmts)?;
// function.chunk contains the bytecode
```

## Constants Pool

Each `Chunk` has a constants pool (`Vec<Value>`) for literals. `Constant(idx)` pushes `constants[idx]` onto the stack.
