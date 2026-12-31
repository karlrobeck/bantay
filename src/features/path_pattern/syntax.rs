//! Validation and compilation of path-pattern text into segments.

use crate::features::path_pattern::CaptureMode;
use crate::features::path_pattern::error::{PathPatternError, PathPatternErrorKind};
use crate::shared::keywords;
use crate::shared::span::Span;

/// One `/`-separated segment of a compiled path pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Segment {
    /// A complete `**` segment matching zero or more path segments.
    DoubleStar,
    /// A segment made of literal and wildcard atoms.
    Atoms(Vec<Atom>),
}

/// One atom within a path-pattern segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Atom {
    Literal(char),
    Star,
    Question,
    Alternation(Vec<String>),
    Capture(String),
}

/// A character scanned from inside braces, remembering whether it was escaped.
#[derive(Clone, Copy, Debug)]
struct BraceChar {
    ch: char,
    escaped: bool,
}

/// Parses and validates `text`, tagging every error with `span`.
pub(super) fn parse(
    text: &str,
    span: Span,
    mode: CaptureMode,
) -> Result<Vec<Segment>, PathPatternError> {
    if text.is_empty() {
        return Err(error(span, PathPatternErrorKind::Empty));
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.first() == Some(&'/') {
        return Err(error(span, PathPatternErrorKind::AbsolutePath));
    }
    if chars.last() == Some(&'/') {
        return Err(error(span, PathPatternErrorKind::TrailingSlash));
    }

    let mut segments = Vec::new();
    let mut current = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        match ch {
            '/' => {
                if current.is_empty() {
                    return Err(error(span, PathPatternErrorKind::EmptySegment));
                }
                segments.push(finish_segment(std::mem::take(&mut current), span)?);
                index += 1;
            }
            '\\' => {
                let (literal, next) = parse_escape(&chars, index, span)?;
                current.push(Atom::Literal(literal));
                index = next;
            }
            '*' => {
                current.push(Atom::Star);
                index += 1;
            }
            '?' => {
                current.push(Atom::Question);
                index += 1;
            }
            '{' => {
                let (atom, next) = parse_brace(&chars, index, span, mode)?;
                current.push(atom);
                index = next;
            }
            '}' => return Err(error(span, PathPatternErrorKind::UnmatchedBrace)),
            other => {
                current.push(Atom::Literal(other));
                index += 1;
            }
        }
    }
    if current.is_empty() {
        return Err(error(span, PathPatternErrorKind::EmptySegment));
    }
    segments.push(finish_segment(current, span)?);
    Ok(collapse_double_stars(segments))
}

fn collapse_double_stars(segments: Vec<Segment>) -> Vec<Segment> {
    let mut collapsed: Vec<Segment> = Vec::with_capacity(segments.len());
    for segment in segments {
        if matches!(segment, Segment::DoubleStar)
            && matches!(collapsed.last(), Some(Segment::DoubleStar))
        {
            continue;
        }
        collapsed.push(segment);
    }
    collapsed
}

const fn error(span: Span, kind: PathPatternErrorKind) -> PathPatternError {
    PathPatternError::new(span, kind)
}

fn finish_segment(atoms: Vec<Atom>, span: Span) -> Result<Segment, PathPatternError> {
    if matches!(atoms.as_slice(), [Atom::Star, Atom::Star]) {
        return Ok(Segment::DoubleStar);
    }
    let literal: Option<String> = atoms
        .iter()
        .map(|atom| match atom {
            Atom::Literal(ch) => Some(*ch),
            _ => None,
        })
        .collect();
    if let Some(text) = literal {
        if text == "." {
            return Err(error(span, PathPatternErrorKind::DotSegment));
        }
        if text == ".." {
            return Err(error(span, PathPatternErrorKind::DotDotSegment));
        }
    }
    let mut collapsed: Vec<Atom> = Vec::with_capacity(atoms.len());
    for atom in atoms {
        if matches!(atom, Atom::Star) && matches!(collapsed.last(), Some(Atom::Star)) {
            continue;
        }
        collapsed.push(atom);
    }
    Ok(Segment::Atoms(collapsed))
}

/// Parses an escape at `index` (which must point at `\`), returning the literal and next index.
fn parse_escape(
    chars: &[char],
    index: usize,
    span: Span,
) -> Result<(char, usize), PathPatternError> {
    let Some(&escaped) = chars.get(index + 1) else {
        return Err(error(
            span,
            PathPatternErrorKind::InvalidEscape("\\".to_owned()),
        ));
    };
    if matches!(escaped, '"' | '\\' | '*' | '?' | '{' | '}' | '[' | ']') {
        Ok((escaped, index + 2))
    } else {
        Err(error(
            span,
            PathPatternErrorKind::InvalidEscape(format!("\\{escaped}")),
        ))
    }
}

/// Parses a `{...}` construct at `start` (which must point at `{`), returning its atom.
fn parse_brace(
    chars: &[char],
    start: usize,
    span: Span,
    mode: CaptureMode,
) -> Result<(Atom, usize), PathPatternError> {
    let mut parts: Vec<Vec<BraceChar>> = vec![Vec::new()];
    let mut has_comma = false;
    let mut index = start + 1;
    let mut closed = false;
    while index < chars.len() {
        let ch = chars[index];
        match ch {
            '\\' => {
                let (literal, next) = parse_escape(chars, index, span)?;
                push_brace_char(&mut parts, literal, true);
                index = next;
            }
            '}' => {
                index += 1;
                closed = true;
                break;
            }
            ',' => {
                has_comma = true;
                parts.push(Vec::new());
                index += 1;
            }
            other => {
                push_brace_char(&mut parts, other, false);
                index += 1;
            }
        }
    }
    if !closed {
        return Err(error(span, PathPatternErrorKind::UnclosedBrace));
    }
    if has_comma {
        return parse_alternation(parts, span, index);
    }
    let content: String = parts
        .into_iter()
        .next()
        .unwrap_or_default()
        .into_iter()
        .map(|brace_char| brace_char.ch)
        .collect();
    parse_capture(content, span, mode, index)
}

fn push_brace_char(parts: &mut [Vec<BraceChar>], ch: char, escaped: bool) {
    if let Some(part) = parts.last_mut() {
        part.push(BraceChar { ch, escaped });
    }
}

fn parse_alternation(
    parts: Vec<Vec<BraceChar>>,
    span: Span,
    next: usize,
) -> Result<(Atom, usize), PathPatternError> {
    let mut alternatives = Vec::with_capacity(parts.len());
    for part in parts {
        if part.is_empty() {
            return Err(error(span, PathPatternErrorKind::EmptyAlternation));
        }
        let mut text = String::new();
        for brace_char in part {
            if !brace_char.escaped && matches!(brace_char.ch, '*' | '?' | '{' | '}' | '/') {
                return Err(error(span, PathPatternErrorKind::InvalidAlternation));
            }
            text.push(brace_char.ch);
        }
        if text == "." {
            return Err(error(span, PathPatternErrorKind::DotSegment));
        }
        if text == ".." {
            return Err(error(span, PathPatternErrorKind::DotDotSegment));
        }
        alternatives.push(text);
    }
    Ok((Atom::Alternation(alternatives), next))
}

fn parse_capture(
    name: String,
    span: Span,
    mode: CaptureMode,
    next: usize,
) -> Result<(Atom, usize), PathPatternError> {
    if name.is_empty() {
        return Err(error(span, PathPatternErrorKind::EmptyBraces));
    }
    if !is_capture_name(&name) {
        return Err(error(span, PathPatternErrorKind::InvalidCaptureName(name)));
    }
    if keywords::is_reserved(&name) {
        return Err(error(span, PathPatternErrorKind::ReservedCaptureName(name)));
    }
    if mode == CaptureMode::Forbid {
        return Err(error(span, PathPatternErrorKind::CaptureNotAllowed(name)));
    }
    Ok((Atom::Capture(name), next))
}

fn is_capture_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_lowercase() || first == '_') {
        return false;
    }
    chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
}
