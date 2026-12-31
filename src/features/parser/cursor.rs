use crate::features::parser::ast::{Ident, NumberLiteral, PathPatternLiteral, StringLiteral};
use crate::features::parser::error::{ParseError, SyntaxError};
use crate::features::tokenizer::token::{Token, TokenKind};
use crate::shared::span::Span;

/// A token cursor with one-token and two-token lookahead.
pub struct Cursor<'a> {
    tokens: &'a [Token],
    index: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) const fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, index: 0 }
    }

    pub(crate) fn peek(&self) -> &Token {
        self.peek_at(0)
    }

    pub(crate) fn peek_at(&self, offset: usize) -> &Token {
        self.tokens
            .get(self.index.saturating_add(offset))
            .or_else(|| self.tokens.last())
            .expect("a token stream always ends with an EOF token")
    }

    pub(crate) fn bump(&mut self) -> Token {
        let token = self.peek().clone();
        if self.index + 1 < self.tokens.len() {
            self.index += 1;
        }
        token
    }

    pub(crate) fn at_eof(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }

    pub(crate) fn at(&self, kind: &TokenKind) -> bool {
        &self.peek().kind == kind
    }

    pub(crate) fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    pub(crate) fn expect(
        &mut self,
        kind: &TokenKind,
        expected: &'static str,
    ) -> Result<Span, ParseError> {
        if self.at(kind) {
            Ok(self.bump().span)
        } else {
            Err(self.error(expected))
        }
    }

    pub(crate) fn at_word(&self, word: &str) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(name) if name == word)
    }

    pub(crate) fn eat_word(&mut self, word: &str) -> bool {
        if self.at_word(word) {
            self.bump();
            true
        } else {
            false
        }
    }

    pub(crate) fn expect_word(
        &mut self,
        word: &str,
        expected: &'static str,
    ) -> Result<Span, ParseError> {
        if self.at_word(word) {
            Ok(self.bump().span)
        } else {
            Err(self.error(expected))
        }
    }

    /// The span of the most recently consumed token.
    pub(crate) fn previous_span(&self) -> Span {
        let index = self.index.saturating_sub(1);
        self.tokens
            .get(index)
            .map_or_else(|| self.peek().span, |token| token.span)
    }

    pub(crate) fn error(&self, expected: &'static str) -> ParseError {
        ParseError::Syntax(SyntaxError {
            span: self.peek().span,
            expected,
            found: self.peek().kind.describe(),
        })
    }

    pub(crate) const fn error_at(span: Span, expected: &'static str, found: String) -> ParseError {
        ParseError::Syntax(SyntaxError {
            span,
            expected,
            found,
        })
    }

    pub(crate) fn expect_ident(&mut self, expected: &'static str) -> Result<Ident, ParseError> {
        let name = match &self.peek().kind {
            TokenKind::Ident(name) => name.clone(),
            _ => return Err(self.error(expected)),
        };
        let span = self.bump().span;
        Ok(Ident::new(name, span))
    }

    pub(crate) fn expect_string(
        &mut self,
        expected: &'static str,
    ) -> Result<StringLiteral, ParseError> {
        let value = match &self.peek().kind {
            TokenKind::String(value) => value.clone(),
            _ => return Err(self.error(expected)),
        };
        let span = self.bump().span;
        Ok(StringLiteral::new(value, span))
    }

    pub(crate) fn expect_path_pattern(
        &mut self,
        expected: &'static str,
    ) -> Result<PathPatternLiteral, ParseError> {
        let text = match &self.peek().kind {
            TokenKind::PathPattern(text) => text.clone(),
            _ => return Err(self.error(expected)),
        };
        let span = self.bump().span;
        Ok(PathPatternLiteral { text, span })
    }

    pub(crate) fn expect_metavar(&mut self, expected: &'static str) -> Result<Ident, ParseError> {
        let name = match &self.peek().kind {
            TokenKind::Metavar(name) => name.clone(),
            _ => return Err(self.error(expected)),
        };
        let span = self.bump().span;
        Ok(Ident::new(name, span))
    }

    pub(crate) fn expect_number(
        &mut self,
        expected: &'static str,
    ) -> Result<NumberLiteral, ParseError> {
        let text = match &self.peek().kind {
            TokenKind::Number(text) => text.clone(),
            _ => return Err(self.error(expected)),
        };
        let span = self.bump().span;
        Ok(NumberLiteral::new(false, text, span))
    }

    pub(crate) fn expect_integer(
        &mut self,
        expected: &'static str,
    ) -> Result<NumberLiteral, ParseError> {
        let number = self.expect_number(expected)?;
        if number.is_integer() {
            Ok(number)
        } else {
            Err(Self::error_at(
                number.span,
                expected,
                format!("number `{}`", number.text),
            ))
        }
    }

    pub(crate) fn expect_bool(&mut self, expected: &'static str) -> Result<bool, ParseError> {
        if self.eat_word("true") {
            Ok(true)
        } else if self.eat_word("false") {
            Ok(false)
        } else {
            Err(self.error(expected))
        }
    }
}
