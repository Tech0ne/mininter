# Lexer

The lexer (`src/lexer/mod.rs`) is iterator-based, producing tokens one at a time.

## Key API

```rust
pub struct Lexer { /* ... */ }

impl Lexer {
    pub fn new(source: &str) -> Self;
    pub fn next_token(&mut self) -> Result<Token, LexError>;
    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexError>;
}
```

- `next_token()` — returns the next token, advancing the cursor
- `tokenize()` — convenience: collects all tokens into a `Vec`

## Token Types

See `TokenKind` in `src/lexer/token.rs` for the full enum. Key categories:

- **Literals**: `Number`, `StringLiteral`, `Identifier`
- **Keywords**: `Function`, `End`, `If`, `Then`, `Else`, `While`, `For`, `In`, `Return`, `And`, `Or`, `Not`, `New`, `Isa`, `True`, `False`, `Null`, `Mod`, `Break`, `Continue`, `Self_`
- **Operators**: `Plus`, `Minus`, `Star`, `Slash`, `Percent`, `Caret`, `At`, `EqualEqual`, `NotEqual`, `Less`, `Greater`, `LessEqual`, `GreaterEqual`
- **Delimiters**: `LeftParen`, `RightParen`, `LeftBracket`, `RightBracket`, `LeftBrace`, `RightBrace`, `Comma`, `Colon`, `Dot`, `Semicolon`
- **Special**: `Equal`, `Newline`, `Eof`
