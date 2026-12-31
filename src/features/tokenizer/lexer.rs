use crate::features::tokenizer::error::{LexError, LexErrorKind, Unterminated};
use crate::features::tokenizer::keywords;
use crate::features::tokenizer::token::{LexMode, SnippetLanguage, Token, TokenKind};
use crate::shared::span::{Position, Span};

/// Tokenizes `source` according to `mode`.
///
/// Trivia (whitespace and comments) is consumed and not emitted. The returned stream always ends
/// with [`TokenKind::Eof`], whose span is zero-width at the end of the source.
pub fn tokenize(source: &str, mode: LexMode) -> Result<Vec<Token>, LexError> {
    if mode == LexMode::Test {
        if let Some(position) = find_carriage_return(source) {
            let end = Position::new(position.offset + 1, position.line, position.column + 1);
            return Err(LexError {
                span: Span::new(position, end),
                kind: LexErrorKind::CarriageReturnInTestFile,
            });
        }
    }
    Lexer::new(source, mode).run()
}

fn find_carriage_return(source: &str) -> Option<Position> {
    let mut line = 1;
    let mut column = 1;
    for (offset, ch) in source.char_indices() {
        if ch == '\r' {
            return Some(Position::new(offset, line, column));
        }
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    None
}

const fn is_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

const fn is_ident_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

struct Lexer<'a> {
    source: &'a str,
    mode: LexMode,
    offset: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    const fn new(source: &'a str, mode: LexMode) -> Self {
        Self {
            source,
            mode,
            offset: 0,
            line: 1,
            column: 1,
        }
    }

    fn run(mut self) -> Result<Vec<Token>, LexError> {
        let mut tokens = Vec::new();
        loop {
            self.skip_trivia()?;
            let start = self.position();
            let Some(ch) = self.peek_char() else {
                tokens.push(Token {
                    kind: TokenKind::Eof,
                    span: Span::new(start, start),
                });
                return Ok(tokens);
            };
            let kind = self.lex_token(ch, start)?;
            tokens.push(Token {
                kind,
                span: Span::new(start, self.position()),
            });
        }
    }

    const fn position(&self) -> Position {
        Position::new(self.offset, self.line, self.column)
    }

    fn remaining(&self) -> &'a str {
        &self.source[self.offset..]
    }

    fn slice_from(&self, start: Position) -> &'a str {
        &self.source[start.offset..self.offset]
    }

    fn peek_char(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn peek_second(&self) -> Option<char> {
        self.remaining().chars().nth(1)
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.remaining().starts_with(prefix)
    }

    fn bump_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.offset += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn skip_trivia(&mut self) -> Result<(), LexError> {
        loop {
            match self.peek_char() {
                Some(' ' | '\t' | '\n') => {
                    self.bump_char();
                }
                Some('\r') if self.mode == LexMode::Rule => {
                    self.bump_char();
                }
                Some('/') if self.peek_second() == Some('/') => {
                    while let Some(ch) = self.peek_char() {
                        if ch == '\n' {
                            break;
                        }
                        self.bump_char();
                    }
                }
                Some('/') if self.peek_second() == Some('*') => {
                    let start = self.position();
                    self.bump_char();
                    self.bump_char();
                    let mut closed = false;
                    while let Some(ch) = self.peek_char() {
                        if ch == '*' && self.peek_second() == Some('/') {
                            self.bump_char();
                            self.bump_char();
                            closed = true;
                            break;
                        }
                        self.bump_char();
                    }
                    if !closed {
                        return Err(LexError {
                            span: Span::new(start, self.position()),
                            kind: LexErrorKind::Unterminated(Unterminated::BlockComment),
                        });
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn lex_token(&mut self, ch: char, start: Position) -> Result<TokenKind, LexError> {
        match ch {
            '"' => {
                if self.mode == LexMode::Test && self.starts_with("\"\"\"") {
                    self.lex_text(start, "\"\"\"")
                } else {
                    self.lex_string(start)
                }
            }
            '\'' => {
                if self.mode == LexMode::Test && self.starts_with("'''") {
                    self.lex_text(start, "'''")
                } else {
                    self.bump_char();
                    let kind = if self.mode == LexMode::Test {
                        LexErrorKind::InvalidTextDelimiter
                    } else {
                        LexErrorKind::ReservedCharacter('\'')
                    };
                    Err(LexError {
                        span: Span::new(start, self.position()),
                        kind,
                    })
                }
            }
            '`' => self.lex_snippet(start),
            '$' => self.lex_metavar(start),
            '@' => {
                if self.mode == LexMode::Test {
                    self.lex_param(start)
                } else {
                    Err(self.single_char_error(start, ch, true))
                }
            }
            'r' => {
                if self.peek_second() == Some('"') {
                    self.lex_quoted_literal(start, 1, Unterminated::Regex, TokenKind::Regex)
                } else {
                    self.lex_ident_or_language_snippet(start)
                }
            }
            'p' => {
                if self.peek_second() == Some('"') {
                    self.lex_path_pattern(start)
                } else {
                    self.lex_ident_or_language_snippet(start)
                }
            }
            'j' => {
                if self.starts_with("jp\"") {
                    self.lex_quoted_literal(start, 2, Unterminated::JsonPath, TokenKind::JsonPath)
                } else {
                    self.lex_ident_or_language_snippet(start)
                }
            }
            'x' => {
                if self.starts_with("xp\"") {
                    self.lex_quoted_literal(start, 2, Unterminated::XPath, TokenKind::XPath)
                } else {
                    self.lex_ident_or_language_snippet(start)
                }
            }
            _ => self.lex_operator_or_punctuation(ch, start),
        }
    }

    fn lex_operator_or_punctuation(
        &mut self,
        ch: char,
        start: Position,
    ) -> Result<TokenKind, LexError> {
        match ch {
            '(' => {
                self.bump_char();
                Ok(TokenKind::LParen)
            }
            ')' => {
                self.bump_char();
                Ok(TokenKind::RParen)
            }
            '{' => {
                self.bump_char();
                Ok(TokenKind::LBrace)
            }
            '}' => {
                self.bump_char();
                Ok(TokenKind::RBrace)
            }
            '[' => {
                self.bump_char();
                Ok(TokenKind::LBracket)
            }
            ']' => {
                self.bump_char();
                Ok(TokenKind::RBracket)
            }
            ',' => {
                self.bump_char();
                Ok(TokenKind::Comma)
            }
            '.' => {
                self.bump_char();
                Ok(TokenKind::Dot)
            }
            '=' => {
                self.bump_char();
                if self.peek_char() == Some('>') {
                    self.bump_char();
                    Ok(TokenKind::FatArrow)
                } else {
                    Ok(TokenKind::Eq)
                }
            }
            '<' => {
                if self.peek_second() == Some(':') {
                    self.bump_char();
                    self.bump_char();
                    Ok(TokenKind::MatchOp)
                } else {
                    Err(self.single_char_error(start, ch, true))
                }
            }
            '+' => {
                if self.peek_second() == Some('=') {
                    self.bump_char();
                    self.bump_char();
                    Ok(TokenKind::PlusEq)
                } else {
                    Err(self.single_char_error(start, ch, true))
                }
            }
            '!' => {
                self.bump_char();
                Ok(TokenKind::Bang)
            }
            '-' => {
                self.bump_char();
                Ok(TokenKind::Minus)
            }
            ';' | ':' | '?' | '|' | '&' | '#' | '~' | '/' | '%' | '>' | '\\' => {
                Err(self.single_char_error(start, ch, true))
            }
            _ if ch.is_ascii_digit() => Ok(self.lex_number()),
            _ if is_ident_start(ch) => self.lex_ident_or_language_snippet(start),
            _ => Err(self.single_char_error(start, ch, false)),
        }
    }

    fn single_char_error(&mut self, start: Position, ch: char, reserved: bool) -> LexError {
        self.bump_char();
        let kind = if reserved {
            LexErrorKind::ReservedCharacter(ch)
        } else {
            LexErrorKind::UnexpectedCharacter(ch)
        };
        LexError {
            span: Span::new(start, self.position()),
            kind,
        }
    }

    fn newline_error(&mut self) -> LexError {
        let start = self.position();
        self.bump_char();
        LexError {
            span: Span::new(start, self.position()),
            kind: LexErrorKind::NewlineInLiteral,
        }
    }

    const fn unterminated(&self, start: Position, what: Unterminated) -> LexError {
        LexError {
            span: Span::new(start, self.position()),
            kind: LexErrorKind::Unterminated(what),
        }
    }

    fn lex_string(&mut self, start: Position) -> Result<TokenKind, LexError> {
        self.bump_char();
        let mut text = String::new();
        loop {
            let Some(ch) = self.peek_char() else {
                return Err(self.unterminated(start, Unterminated::String));
            };
            match ch {
                '"' => {
                    self.bump_char();
                    return Ok(TokenKind::String(text));
                }
                '\n' | '\r' => return Err(self.newline_error()),
                '\\' => {
                    let escape_start = self.position();
                    self.bump_char();
                    let Some(escaped) = self.peek_char() else {
                        return Err(self.unterminated(start, Unterminated::String));
                    };
                    match escaped {
                        '"' => {
                            self.bump_char();
                            text.push('"');
                        }
                        '\\' => {
                            self.bump_char();
                            text.push('\\');
                        }
                        'n' => {
                            self.bump_char();
                            text.push('\n');
                        }
                        'r' => {
                            self.bump_char();
                            text.push('\r');
                        }
                        't' => {
                            self.bump_char();
                            text.push('\t');
                        }
                        '0' => {
                            self.bump_char();
                            text.push('\0');
                        }
                        'u' => text.push(self.lex_unicode_escape(escape_start)?),
                        '\n' | '\r' => return Err(self.newline_error()),
                        _ => {
                            self.bump_char();
                            let raw = self.slice_from(escape_start).to_owned();
                            return Err(LexError {
                                span: Span::new(escape_start, self.position()),
                                kind: LexErrorKind::InvalidEscape(raw),
                            });
                        }
                    }
                }
                _ => {
                    self.bump_char();
                    text.push(ch);
                }
            }
        }
    }

    fn lex_unicode_escape(&mut self, escape_start: Position) -> Result<char, LexError> {
        let fail = |lexer: &Self| LexError {
            span: Span::new(escape_start, lexer.position()),
            kind: LexErrorKind::InvalidUnicodeEscape(
                lexer.source[escape_start.offset..lexer.offset].to_owned(),
            ),
        };
        self.bump_char();
        let Some(next) = self.peek_char() else {
            return Err(fail(self));
        };
        if next != '{' {
            if next != '"' {
                self.bump_char();
            }
            return Err(fail(self));
        }
        self.bump_char();
        let mut digits = String::new();
        let mut too_many = false;
        while let Some(ch) = self.peek_char() {
            if ch.is_ascii_hexdigit() {
                if digits.len() == 6 {
                    too_many = true;
                } else {
                    digits.push(ch);
                }
                self.bump_char();
            } else {
                break;
            }
        }
        if too_many {
            if self.peek_char() == Some('}') {
                self.bump_char();
            }
            return Err(fail(self));
        }
        if digits.is_empty() {
            if self.peek_char() == Some('}') {
                self.bump_char();
            }
            return Err(fail(self));
        }
        if self.peek_char() != Some('}') {
            return Err(fail(self));
        }
        self.bump_char();
        let Ok(value) = u32::from_str_radix(&digits, 16) else {
            return Err(fail(self));
        };
        char::from_u32(value).ok_or_else(|| fail(self))
    }

    fn lex_snippet(&mut self, start: Position) -> Result<TokenKind, LexError> {
        self.bump_char();
        let body_start = self.offset;
        loop {
            let Some(ch) = self.peek_char() else {
                return Err(self.unterminated(start, Unterminated::Snippet));
            };
            match ch {
                '`' => {
                    let text = self.source[body_start..self.offset].to_owned();
                    self.bump_char();
                    return Ok(TokenKind::Snippet(text));
                }
                '\\' => {
                    self.bump_char();
                    if self.peek_char().is_none() {
                        return Err(self.unterminated(start, Unterminated::Snippet));
                    }
                    self.bump_char();
                }
                '$' => {
                    let metavar_start = self.position();
                    self.lex_metavar(metavar_start)?;
                }
                _ => {
                    self.bump_char();
                }
            }
        }
    }

    fn lex_quoted_literal(
        &mut self,
        start: Position,
        prefix_chars: usize,
        unterminated: Unterminated,
        make: fn(String) -> TokenKind,
    ) -> Result<TokenKind, LexError> {
        for _ in 0..prefix_chars {
            self.bump_char();
        }
        self.bump_char();
        let mut text = String::new();
        loop {
            let Some(ch) = self.peek_char() else {
                return Err(self.unterminated(start, unterminated));
            };
            match ch {
                '"' => {
                    self.bump_char();
                    return Ok(make(text));
                }
                '\n' | '\r' => return Err(self.newline_error()),
                '\\' => {
                    self.bump_char();
                    match self.peek_char() {
                        Some('"') => {
                            self.bump_char();
                            text.push('"');
                        }
                        Some('\n' | '\r') => return Err(self.newline_error()),
                        Some(other) => {
                            self.bump_char();
                            text.push('\\');
                            text.push(other);
                        }
                        None => return Err(self.unterminated(start, unterminated)),
                    }
                }
                _ => {
                    self.bump_char();
                    text.push(ch);
                }
            }
        }
    }

    fn lex_path_pattern(&mut self, start: Position) -> Result<TokenKind, LexError> {
        self.bump_char();
        self.bump_char();
        let mut text = String::new();
        loop {
            let Some(ch) = self.peek_char() else {
                return Err(self.unterminated(start, Unterminated::PathPattern));
            };
            match ch {
                '"' => {
                    self.bump_char();
                    return Ok(TokenKind::PathPattern(text));
                }
                '\n' | '\r' => return Err(self.newline_error()),
                '\\' => {
                    let escape_start = self.position();
                    self.bump_char();
                    match self.peek_char() {
                        Some('"') => {
                            self.bump_char();
                            text.push('"');
                        }
                        Some('\n' | '\r') => return Err(self.newline_error()),
                        Some(escaped @ ('\\' | '*' | '?' | '{' | '}' | '[' | ']')) => {
                            self.bump_char();
                            text.push('\\');
                            text.push(escaped);
                        }
                        Some(_) => {
                            self.bump_char();
                            let raw = self.slice_from(escape_start).to_owned();
                            return Err(LexError {
                                span: Span::new(escape_start, self.position()),
                                kind: LexErrorKind::InvalidEscape(raw),
                            });
                        }
                        None => return Err(self.unterminated(start, Unterminated::PathPattern)),
                    }
                }
                _ => {
                    self.bump_char();
                    text.push(ch);
                }
            }
        }
    }

    fn lex_text(&mut self, start: Position, delimiter: &str) -> Result<TokenKind, LexError> {
        for _ in 0..3 {
            self.bump_char();
        }
        if self.peek_char() == Some('\n') {
            self.bump_char();
        }
        let content_start = self.offset;
        loop {
            if self.starts_with(delimiter) {
                let content = self.source[content_start..self.offset].to_owned();
                for _ in 0..3 {
                    self.bump_char();
                }
                return Ok(TokenKind::Text(content));
            }
            if self.peek_char().is_none() {
                return Err(self.unterminated(start, Unterminated::Text));
            }
            self.bump_char();
        }
    }

    fn lex_ident_or_language_snippet(&mut self, start: Position) -> Result<TokenKind, LexError> {
        let word_start = self.offset;
        self.bump_char();
        while let Some(ch) = self.peek_char() {
            if is_ident_continue(ch) {
                self.bump_char();
            } else {
                break;
            }
        }
        let word = &self.source[word_start..self.offset];
        if self.peek_char() == Some('"') {
            if let Some(language) = SnippetLanguage::parse(word) {
                let text = self.lex_language_snippet_body(start)?;
                return Ok(TokenKind::LanguageSnippet { language, text });
            }
        }
        Ok(TokenKind::Ident(word.to_owned()))
    }

    fn lex_language_snippet_body(&mut self, start: Position) -> Result<String, LexError> {
        self.bump_char();
        let body_start = self.offset;
        loop {
            let Some(ch) = self.peek_char() else {
                return Err(self.unterminated(start, Unterminated::LanguageSnippet));
            };
            match ch {
                '"' => {
                    let text = self.source[body_start..self.offset].to_owned();
                    self.bump_char();
                    return Ok(text);
                }
                '\n' | '\r' => return Err(self.newline_error()),
                '\\' => {
                    self.bump_char();
                    match self.peek_char() {
                        Some('\n' | '\r') => return Err(self.newline_error()),
                        Some(_) => {
                            self.bump_char();
                        }
                        None => {
                            return Err(self.unterminated(start, Unterminated::LanguageSnippet));
                        }
                    }
                }
                '$' => {
                    let metavar_start = self.position();
                    self.lex_metavar(metavar_start)?;
                }
                _ => {
                    self.bump_char();
                }
            }
        }
    }

    fn lex_number(&mut self) -> TokenKind {
        let number_start = self.offset;
        while matches!(self.peek_char(), Some(ch) if ch.is_ascii_digit()) {
            self.bump_char();
        }
        if self.peek_char() == Some('.') {
            let mut lookahead = self.remaining().chars();
            lookahead.next();
            if lookahead.next().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump_char();
                while matches!(self.peek_char(), Some(ch) if ch.is_ascii_digit()) {
                    self.bump_char();
                }
            }
        }
        TokenKind::Number(self.source[number_start..self.offset].to_owned())
    }

    fn metavar_error(&self, start: Position) -> LexError {
        LexError {
            span: Span::new(start, self.position()),
            kind: LexErrorKind::InvalidMetavar(self.slice_from(start).to_owned()),
        }
    }

    fn consume_ident_continue(&mut self) {
        while matches!(self.peek_char(), Some(ch) if is_ident_continue(ch)) {
            self.bump_char();
        }
    }

    fn lex_metavar(&mut self, start: Position) -> Result<TokenKind, LexError> {
        self.bump_char();
        let Some(next) = self.peek_char() else {
            return Err(self.metavar_error(start));
        };
        if next == '{' {
            self.bump_char();
            let Some(first) = self.peek_char() else {
                return Err(self.metavar_error(start));
            };
            if !is_ident_start(first) {
                if is_ident_continue(first) {
                    self.consume_ident_continue();
                    if self.peek_char() == Some('}') {
                        self.bump_char();
                    }
                } else if !matches!(first, '"' | '`' | '\n' | '\r') {
                    self.bump_char();
                }
                return Err(self.metavar_error(start));
            }
            let name_start = self.offset;
            self.bump_char();
            self.consume_ident_continue();
            let name = self.source[name_start..self.offset].to_owned();
            if name == "_" {
                if self.peek_char() == Some('}') {
                    self.bump_char();
                }
                return Err(self.metavar_error(start));
            }
            if self.peek_char() != Some('}') {
                return Err(self.metavar_error(start));
            }
            self.bump_char();
            return Ok(TokenKind::Metavar(name));
        }
        if next == '.' {
            if self.starts_with("...") {
                self.bump_char();
                self.bump_char();
                self.bump_char();
                return Ok(TokenKind::SpreadMetavar);
            }
            while self.peek_char() == Some('.') {
                self.bump_char();
            }
            return Err(self.metavar_error(start));
        }
        if is_ident_start(next) {
            let name_start = self.offset;
            self.bump_char();
            self.consume_ident_continue();
            let name = self.source[name_start..self.offset].to_owned();
            if name == "_" {
                return Ok(TokenKind::AnonMetavar);
            }
            return Ok(TokenKind::Metavar(name));
        }
        if is_ident_continue(next) {
            self.consume_ident_continue();
        }
        Err(self.metavar_error(start))
    }

    fn placeholder_error(&self, start: Position) -> LexError {
        LexError {
            span: Span::new(start, self.position()),
            kind: LexErrorKind::InvalidPlaceholder(self.slice_from(start).to_owned()),
        }
    }

    fn lex_param(&mut self, start: Position) -> Result<TokenKind, LexError> {
        self.bump_char();
        if self.peek_char() != Some('{') {
            if matches!(self.peek_char(), Some(ch) if is_ident_continue(ch)) {
                self.consume_ident_continue();
            } else if self.peek_char().is_some() {
                self.bump_char();
            }
            return Err(self.placeholder_error(start));
        }
        self.bump_char();
        let Some(first) = self.peek_char() else {
            return Err(self.placeholder_error(start));
        };
        if !is_ident_start(first) {
            if is_ident_continue(first) {
                self.consume_ident_continue();
                if self.peek_char() == Some('}') {
                    self.bump_char();
                }
            } else {
                self.bump_char();
            }
            return Err(self.placeholder_error(start));
        }
        let name_start = self.offset;
        self.bump_char();
        self.consume_ident_continue();
        let name = self.source[name_start..self.offset].to_owned();
        if self.peek_char() != Some('}') {
            return Err(self.placeholder_error(start));
        }
        self.bump_char();
        if keywords::is_reserved(&name) {
            return Err(self.placeholder_error(start));
        }
        Ok(TokenKind::Param(name))
    }
}
