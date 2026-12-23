//! Syntax configuration.
//!
//! Every block delimiter and keyword sequence lives here.
//! To switch from MiniScript-style `function ... end function` to brace-style
//! `fn(...) { ... }`, change the functions below — no other file needs editing.

use crate::lexer::TokenKind;

pub fn function_start() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::LBrace]
    } else {
        &[]
    }
}

pub fn function_end() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::RBrace]
    } else {
        &[TokenKind::End, TokenKind::Function]
    }
}

pub fn if_start() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::LBrace]
    } else {
        &[TokenKind::Then]
    }
}

pub fn if_end() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::RBrace]
    } else {
        &[TokenKind::End, TokenKind::If]
    }
}

pub fn else_before() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::RBrace]
    } else {
        &[]
    }
}

pub fn else_after() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::LBrace]
    } else {
        &[]
    }
}

pub fn while_start() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::LBrace]
    } else {
        &[]
    }
}

pub fn while_end() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::RBrace]
    } else {
        &[TokenKind::End, TokenKind::While]
    }
}

pub fn for_start() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::LBrace]
    } else {
        &[]
    }
}

pub fn for_end() -> &'static [TokenKind] {
    if cfg!(feature = "modern-syntax") {
        &[TokenKind::RBrace]
    } else {
        &[TokenKind::End, TokenKind::For]
    }
}
