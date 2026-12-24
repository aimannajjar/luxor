#![doc = include_str!("../README.md")]

use core::fmt;
pub use luxor_macros::Luxor;
use std::{iter::Peekable, marker::PhantomData, str::Chars};

pub trait Tokenizer<'a, O> {
    fn scan_token(&mut self) -> Result<TokenMatch<'a, O>, Error>;
    fn next_token(&mut self) -> Result<TokenMatch<'a, O>, Error>;
    fn is_delimiter(c: char) -> bool {
        c.is_whitespace()
    }
}

pub enum TokenDefinition<T> {
    Delimiter(char, T),
    Keyword(&'static str, T),
    LiteralString(T),
    LiteralDecimal(T),
    LiteralHex(T),
    Identifier(T),
    EOF(T),
}

#[derive(Debug, Clone, Copy)]
pub struct TokenMatch<'a, T> {
    pub token_type: T,
    pub slice: &'a str,
}

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord, Clone, Copy)]
pub enum Error {
    NoMatch,
    UnterminatedStringLiteral,
    InvalidHex,
    InvalidDecimal,
    EOF,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for Error {}

//// Lexer /////
pub struct Lexer<'src, O> {
    source: &'src str,
    iter: Peekable<Chars<'src>>,
    position: usize,
    line: usize,
    column: usize,
    _marker: PhantomData<O>,
}

pub trait Lex<'a, O> {
    fn peek_char(&mut self) -> Option<char>;
    fn char_at(&self, index: usize) -> Option<char>;
    fn advance(&mut self, len: usize);
    fn next_char(&mut self) -> Option<char>;
    fn peek_char_at(&mut self, offset: usize) -> Option<char>;
    fn peek_slice(&self, len: usize) -> Option<&'a str>;
    fn position(&self) -> usize;
    fn source(&self) -> &str;
    fn line(&self) -> usize;
    fn column(&self) -> usize;
    fn from_source(source: &'a str) -> Self;
}

// ----------- Lexer Impl ----------------
impl<'a, O> Lex<'a, O> for Lexer<'a, O> {
    fn from_source(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            line: 0,
            column: 0,
            iter: source.chars().peekable(),
            _marker: PhantomData,
        }
    }

    fn position(&self) -> usize {
        self.position
    }

    fn line(&self) -> usize {
        self.line
    }

    fn column(&self) -> usize {
        self.column
    }

    fn source(&self) -> &str {
        &self.source
    }

    fn peek_char(&mut self) -> Option<char> {
        self.iter.peek().copied()
    }

    fn peek_char_at(&mut self, offset: usize) -> Option<char> {
        self.char_at(self.position + offset)
    }

    fn peek_slice(&self, len: usize) -> Option<&'a str> {
        self.source.get(self.position..self.position + len)
    }

    fn char_at(&self, index: usize) -> Option<char> {
        if let Some(c) = self.source.as_bytes().get(index) {
            let c = *c as char;
            assert!(c.is_ascii(), "Luxor only supports ASCII charset currently");
            Some(c)
        } else {
            None
        }
    }

    fn advance(&mut self, len: usize) {
        if len == 0 {
            return;
        }
        self.position = (self.position + len).clamp(0, self.source.len());
        self.column += len;
        self.iter.nth(len - 1);
    }

    fn next_char(&mut self) -> Option<char> {
        match self.iter.next() {
            Some(c) => {
                self.column += 1;
                if c == '\n' {
                    self.line += 1;
                    self.column = 0;
                } else if !c.is_ascii() {
                    panic!("Luxor only supports ASCII charset currently")
                }

                self.position += 1;
                Some(c)
            }
            None => None,
        }
    }
}
