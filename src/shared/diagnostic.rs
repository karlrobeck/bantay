use crate::shared::span::Span;

/// Formats a single-line error report for a source file.
pub fn format_source_error(path: &str, span: Span, message: &str) -> String {
    format!("{path}:{}:{}: error: {message}", span.line(), span.column())
}
