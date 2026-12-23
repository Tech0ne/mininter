# Summary

[Introduction](./introduction.md)

# Language Reference

- [Getting Started](./language/getting-started.md)
- [Types & Values](./language/types.md)
  - [Numbers](./language/types/numbers.md)
  - [Strings](./language/types/strings.md)
  - [Lists](./language/types/lists.md)
  - [Maps](./language/types/maps.md)
  - [null](./language/types/null.md)
- [Variables & Assignment](./language/variables.md)
- [Operators](./language/operators.md)
- [Control Flow](./language/control-flow.md)
  - [if / else if / else](./language/control-flow/if.md)
  - [while](./language/control-flow/while.md)
  - [for](./language/control-flow/for.md)
  - [break / continue](./language/control-flow/break-continue.md)
- [Functions](./language/functions.md)
  - [Defining Functions](./language/functions/defining.md)
  - [Auto-Invocation & @](./language/functions/auto-invocation.md)
  - [Anonymous Functions](./language/functions/anonymous.md)
- [OOP & Prototypes](./language/oop.md)
  - [Maps as Objects](./language/oop/maps-as-objects.md)
  - [new & __isa](./language/oop/new-isa.md)
  - [Method Binding](./language/oop/method-binding.md)
  - [Prototype Chains](./language/oop/prototype-chains.md)
- [Modules](./language/modules.md)
- [Built-in Functions](./language/builtins.md)
  - [String Methods](./language/builtins/string-methods.md)
  - [List Methods](./language/builtins/list-methods.md)
  - [Map Methods](./language/builtins/map-methods.md)
  - [Math Functions](./language/builtins/math.md)
  - [I/O Functions](./language/builtins/io.md)

# Embedding Guide

- [Overview](./embedding/overview.md)
- [ScriptHost API](./embedding/script-host.md)
- [Calling MiniScript from Rust](./embedding/calling-ms.md)
- [Calling Rust from MiniScript](./embedding/calling-rust.md)
  - [The #\[api\] Macro](./embedding/api-macro.md)
  - [FromValue & IntoValue](./embedding/conversion-traits.md)
- [Events](./embedding/events.md)
- [Hot Reload](./embedding/hot-reload.md)
- [Execution Limits](./embedding/limits.md)
- [Thread Safety](./embedding/thread-safety.md)

# Internals

- [Architecture](./internals/architecture.md)
- [Lexer](./internals/lexer.md)
- [Parser](./internals/parser.md)
- [Compiler & Bytecode](./internals/compiler.md)
- [VM](./internals/vm.md)
- [Configurable Syntax](./internals/configurable-syntax.md)
