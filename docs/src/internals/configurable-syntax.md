# Configurable Syntax

MiniScript-RS allows customizing block delimiters via `src/config.rs`.

## How It Works

`config.rs` exports functions that return `TokenKind` values:

```rust
use crate::lexer::TokenKind;

pub fn function_keyword() -> TokenKind { TokenKind::Function }
pub fn function_end() -> Vec<TokenKind> { vec![TokenKind::End, TokenKind::Function] }
pub fn if_block_start() -> TokenKind { TokenKind::Then }
pub fn if_end() -> Vec<TokenKind> { vec![TokenKind::End, TokenKind::If] }
pub fn while_end() -> Vec<TokenKind> { vec![TokenKind::End, TokenKind::While] }
pub fn for_end() -> Vec<TokenKind> { vec![TokenKind::End, TokenKind::For] }
```

The parser uses these via `expect_sequence()`:

```rust
self.expect_sequence(&config::function_end())?;
// expects `end` followed by `function`
```

## Customizing

To change block delimiters, modify the functions in `config.rs`. For example, to use `endfunction` instead of `end function`, you'd change the token set.

The tokens must already exist in `TokenKind` — this system selects from existing tokens, it doesn't create new syntax.
