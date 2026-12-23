# Parser

The parser (`src/parser/mod.rs`) is a recursive descent parser that consumes tokens directly from the lexer.

## Key API

```rust
pub struct Parser<'src> {
    lexer: Lexer,
    current: Token,
    peeked: Token,
    // ...
}

impl<'src> Parser<'src> {
    pub fn new(lexer: Lexer) -> Self;
    pub fn from_tokens(tokens: Vec<Token>) -> Self;  // legacy
    pub fn parse(&mut self) -> Result<Vec<Stmt>, ParseError>;
}
```

## Two-Token Lookahead

The parser maintains `current` (the token being processed) and `peeked` (one-token lookahead). `advance()` pulls the next token from the lexer.

## AST Nodes

### Statements (`Stmt`)

- `Expression(Expr)` — expression statement
- `Assignment { target, value }` — variable/field assignment
- `If { condition, body, else_body }`
- `While { condition, body }`
- `For { var, iter, body }`
- `Return(Option<Expr>)`
- `Break`, `Continue`
- `Mod(String)` — module import

### Expressions (`Expr`)

- `Number(f64)`, `StringLit(String)`, `Bool(bool)`, `Null`
- `Identifier(String)`
- `BinaryOp { left, op, right }`
- `UnaryOp { op, operand }`
- `Call { function, args }`
- `Index { object, index }`
- `Member { object, field }`
- `ListLiteral(Vec<Expr>)`
- `MapLiteral(Vec<(String, Expr)>)`
- `FunctionDef { params, body }`
- `New(Box<Expr>)`
- `Isa { object, prototype }`
- `AddressOf(Box<Expr>)` — the `@` operator
- `Slice { object, from, to }`
- `Self_`

## Configurable Syntax

Block delimiters are pulled from `config.rs`:

```rust
use crate::config;

// "end function" is config::function_end() → [End, Function]
self.expect_sequence(&config::function_end())?;
```
