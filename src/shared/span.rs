//! Source positions and spans shared by the tokenizer, parser, path-pattern, UAST, and CLI slices.

use std::fmt;

/// A position in a source file: a 0-based byte offset plus 1-based line and column numbers.
///
/// Columns are counted in Unicode scalar values; a tab counts as one column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub(crate) offset: usize,
    pub(crate) line: usize,
    pub(crate) column: usize,
}

impl Position {
    pub(crate) const fn new(offset: usize, line: usize, column: usize) -> Self {
        Self {
            offset,
            line,
            column,
        }
    }
}

/// A source span with an inclusive start and an exclusive end position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub(crate) start: Position,
    pub(crate) end: Position,
}

impl Span {
    pub(crate) const fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }

    /// Returns the smallest span covering both `self` and `other`.
    pub(crate) const fn join(self, other: Self) -> Self {
        let start = if self.start.offset <= other.start.offset {
            self.start
        } else {
            other.start
        };
        let end = if self.end.offset >= other.end.offset {
            self.end
        } else {
            other.end
        };
        Self { start, end }
    }

    pub(crate) const fn line(&self) -> usize {
        self.start.line
    }

    pub(crate) const fn column(&self) -> usize {
        self.start.column
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}-{}:{}",
            self.start.line, self.start.column, self.end.line, self.end.column
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Position, Span};

    fn span(start: usize, end: usize) -> Span {
        Span::new(
            Position::new(start, 1, start + 1),
            Position::new(end, 1, end + 1),
        )
    }

    #[test]
    fn join_covers_both_spans() {
        assert_eq!(span(1, 3).join(span(5, 8)), span(1, 8));
        assert_eq!(span(5, 8).join(span(1, 3)), span(1, 8));
        assert_eq!(span(2, 6).join(span(3, 4)), span(2, 6));
    }
}
