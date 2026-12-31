use crate::features::parser::ast::NumberLiteral;
use crate::features::parser::cursor::Cursor;
use crate::features::parser::error::ParseError;
use crate::features::parser::test_ast::{
    CaseKind, DiagnosticArg, DiagnosticArgValue, DiagnosticAssertion, FileContent, FileOutput,
    ParamRef, ParameterRow, RowEntry, ScalarValue, TemplateInt, TemplatePath, TemplateText,
    TestCase, TestFile, TestItem, TestItemKind, TextLiteral,
};
use crate::features::tokenizer::token::{LexMode, TokenKind};
use crate::features::tokenizer::tokenize;
use crate::shared::span::Span;

/// Tokenizes and parses a `*.test.bantay` test file.
pub fn parse_test_file(source: &str) -> Result<TestFile, ParseError> {
    let tokens = tokenize(source, LexMode::Test)?;
    let mut cursor = Cursor::new(&tokens);
    let file = parse_test(&mut cursor)?;
    if !cursor.at_eof() {
        return Err(cursor.error("end of file"));
    }
    Ok(file)
}

fn parse_test(cursor: &mut Cursor<'_>) -> Result<TestFile, ParseError> {
    let start = cursor.expect_word("test", "`test` declaration")?;
    let rule_id = cursor.expect_ident("rule identifier")?;
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    let mut cases = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBrace) {
            break;
        }
        cases.push(parse_test_case(cursor)?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
    Ok(TestFile {
        rule_id,
        cases,
        span: Span::new(start.start, closing.end),
    })
}

fn parse_test_case(cursor: &mut Cursor<'_>) -> Result<TestCase, ParseError> {
    let start = cursor.peek().span;
    let parameterized = cursor.eat_word("parameterized");
    let kind = if cursor.eat_word("valid") {
        CaseKind::Valid
    } else if cursor.eat_word("invalid") {
        CaseKind::Invalid
    } else {
        let expected = if parameterized {
            "`valid` or `invalid`"
        } else {
            "`valid`, `invalid`, or `parameterized`"
        };
        return Err(cursor.error(expected));
    };
    let name = cursor.expect_string("case name")?;
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    let mut items = Vec::new();
    if parameterized {
        if cursor.at(&TokenKind::RBrace) {
            return Err(cursor.error("parameterized case entry"));
        }
        loop {
            items.push(parse_item(cursor, true)?);
            if !cursor.eat(&TokenKind::Comma) {
                break;
            }
            if cursor.at(&TokenKind::RBrace) {
                break;
            }
        }
    } else {
        loop {
            if cursor.at(&TokenKind::RBrace) {
                break;
            }
            items.push(parse_item(cursor, false)?);
            if !cursor.eat(&TokenKind::Comma) {
                break;
            }
        }
    }
    let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
    Ok(TestCase {
        kind,
        name,
        parameterized,
        items,
        span: Span::new(start.start, closing.end),
    })
}

fn parse_item(cursor: &mut Cursor<'_>, parameterized: bool) -> Result<TestItem, ParseError> {
    let start = cursor.peek().span;
    let word = match &cursor.peek().kind {
        TokenKind::Ident(word) => word.clone(),
        _ => return Err(cursor.error("fixture entry")),
    };
    let accepted = matches!(
        word.as_str(),
        "language"
            | "path"
            | "source"
            | "file"
            | "support"
            | "entries"
            | "diagnostics"
            | "diagnostic"
            | "output"
    ) || (parameterized && matches!(word.as_str(), "fixture" | "parameters"));
    if !accepted {
        return Err(cursor.error("fixture entry"));
    }
    cursor.bump();
    let kind = match word.as_str() {
        "language" => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            TestItemKind::Language(cursor.expect_ident("language identifier")?)
        }
        "path" => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            TestItemKind::Path(parse_template_path(cursor)?)
        }
        "source" => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            TestItemKind::Source(parse_template_text(cursor)?)
        }
        "file" => {
            let path = parse_template_path(cursor)?;
            let content = parse_file_content(cursor)?;
            TestItemKind::File { path, content }
        }
        "support" => {
            cursor.expect_word("file", "`file`")?;
            let path = parse_template_path(cursor)?;
            let content = parse_file_content(cursor)?;
            TestItemKind::SupportFile { path, content }
        }
        "entries" => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            TestItemKind::Entries(parse_entries(cursor)?)
        }
        "diagnostics" => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            TestItemKind::Diagnostics(parse_template_int(cursor)?)
        }
        "diagnostic" => {
            cursor.expect(&TokenKind::LParen, "`(`")?;
            let (args, closing) = parse_diagnostic_args(cursor)?;
            TestItemKind::Diagnostic(DiagnosticAssertion {
                args,
                span: Span::new(start.start, closing.end),
            })
        }
        "output" => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            if cursor.at(&TokenKind::LBracket) {
                let (files, span) = parse_output_map(cursor)?;
                let _ = span;
                TestItemKind::OutputMap(files)
            } else {
                TestItemKind::OutputText(parse_template_text(cursor)?)
            }
        }
        "fixture" if parameterized => {
            cursor.expect(&TokenKind::Eq, "`=`")?;
            TestItemKind::Fixture(cursor.expect_path_pattern("concrete path")?)
        }
        "parameters" if parameterized => {
            let (rows, _closing) = parse_parameters(cursor)?;
            TestItemKind::Parameters(rows)
        }
        _ => return Err(cursor.error("fixture entry")),
    };
    let end = cursor.previous_span();
    Ok(TestItem {
        span: Span::new(start.start, end.end),
        kind,
    })
}

fn parse_file_content(cursor: &mut Cursor<'_>) -> Result<FileContent, ParseError> {
    if cursor.eat(&TokenKind::Eq) {
        Ok(FileContent::Inline(parse_template_text(cursor)?))
    } else if cursor.eat_word("from") {
        Ok(FileContent::From(parse_template_path(cursor)?))
    } else {
        Err(cursor.error("`=` or `from`"))
    }
}

fn expect_param(cursor: &mut Cursor<'_>, expected: &'static str) -> Result<ParamRef, ParseError> {
    let name = match &cursor.peek().kind {
        TokenKind::Param(name) => name.clone(),
        _ => return Err(cursor.error(expected)),
    };
    let span = cursor.bump().span;
    Ok(ParamRef { name, span })
}

fn parse_template_text(cursor: &mut Cursor<'_>) -> Result<TemplateText, ParseError> {
    if matches!(cursor.peek().kind, TokenKind::String(_)) {
        return Ok(TemplateText::String(cursor.expect_string("template text")?));
    }
    if let TokenKind::Text(value) = &cursor.peek().kind {
        let value = value.clone();
        let span = cursor.bump().span;
        return Ok(TemplateText::Text(TextLiteral { value, span }));
    }
    if matches!(cursor.peek().kind, TokenKind::Param(_)) {
        return Ok(TemplateText::Param(expect_param(cursor, "template text")?));
    }
    Err(cursor.error("template text"))
}

fn parse_template_path(cursor: &mut Cursor<'_>) -> Result<TemplatePath, ParseError> {
    if matches!(cursor.peek().kind, TokenKind::PathPattern(_)) {
        return Ok(TemplatePath::PathPattern(
            cursor.expect_path_pattern("template path")?,
        ));
    }
    if matches!(cursor.peek().kind, TokenKind::Param(_)) {
        return Ok(TemplatePath::Param(expect_param(cursor, "template path")?));
    }
    Err(cursor.error("template path"))
}

fn parse_template_int(cursor: &mut Cursor<'_>) -> Result<TemplateInt, ParseError> {
    if matches!(cursor.peek().kind, TokenKind::Number(_)) {
        return Ok(TemplateInt::Int(cursor.expect_integer("integer")?));
    }
    if matches!(cursor.peek().kind, TokenKind::Param(_)) {
        return Ok(TemplateInt::Param(expect_param(
            cursor,
            "template integer",
        )?));
    }
    Err(cursor.error("template integer"))
}

fn parse_entries(cursor: &mut Cursor<'_>) -> Result<Vec<TemplatePath>, ParseError> {
    cursor.expect(&TokenKind::LBracket, "`[`")?;
    let mut items = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBracket) {
            break;
        }
        items.push(parse_template_path(cursor)?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    cursor.expect(&TokenKind::RBracket, "`]`")?;
    Ok(items)
}

fn parse_output_map(cursor: &mut Cursor<'_>) -> Result<(Vec<FileOutput>, Span), ParseError> {
    let open = cursor.expect(&TokenKind::LBracket, "`[`")?;
    let mut files = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBracket) {
            break;
        }
        let start = cursor.expect_word("file", "`file` output")?;
        let path = parse_template_path(cursor)?;
        cursor.expect(&TokenKind::Eq, "`=`")?;
        let text = parse_template_text(cursor)?;
        let end = cursor.previous_span();
        files.push(FileOutput {
            path,
            text,
            span: Span::new(start.start, end.end),
        });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RBracket, "`]`")?;
    Ok((files, Span::new(open.start, closing.end)))
}

fn parse_diagnostic_args(
    cursor: &mut Cursor<'_>,
) -> Result<(Vec<DiagnosticArg>, Span), ParseError> {
    if cursor.at(&TokenKind::RParen) {
        return Err(cursor.error("diagnostic argument"));
    }
    let mut args = Vec::new();
    loop {
        let name = cursor.expect_ident("diagnostic argument")?;
        let value = match name.name.as_str() {
            "message" | "severity" | "fix_kind" => {
                cursor.expect(&TokenKind::Eq, "`=`")?;
                DiagnosticArgValue::Text(parse_template_text(cursor)?)
            }
            "path" => {
                cursor.expect(&TokenKind::Eq, "`=`")?;
                if cursor.eat_word("null") {
                    DiagnosticArgValue::PathOrNull(None)
                } else {
                    DiagnosticArgValue::PathOrNull(Some(parse_template_path(cursor)?))
                }
            }
            "start_line" | "start_column" | "end_line" | "end_column" => {
                cursor.expect(&TokenKind::Eq, "`=`")?;
                DiagnosticArgValue::Int(parse_template_int(cursor)?)
            }
            _ => {
                return Err(Cursor::error_at(
                    name.span,
                    "diagnostic argument",
                    format!("identifier `{}`", name.name),
                ));
            }
        };
        let span = Span::new(name.span.start, cursor.previous_span().end);
        args.push(DiagnosticArg { name, value, span });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
        if cursor.at(&TokenKind::RParen) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RParen, "`)`")?;
    Ok((args, closing))
}

fn parse_parameters(cursor: &mut Cursor<'_>) -> Result<(Vec<ParameterRow>, Span), ParseError> {
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    let mut rows = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBrace) {
            break;
        }
        let start = cursor.expect_word("row", "`row`")?;
        let name = cursor.expect_string("row name")?;
        cursor.expect(&TokenKind::LBrace, "`{`")?;
        let mut entries = Vec::new();
        loop {
            if cursor.at(&TokenKind::RBrace) {
                break;
            }
            let key = cursor.expect_ident("row key")?;
            cursor.expect(&TokenKind::Eq, "`=`")?;
            let value = parse_scalar_value(cursor)?;
            let span = Span::new(key.span.start, cursor.previous_span().end);
            entries.push(RowEntry {
                name: key,
                value,
                span,
            });
            if !cursor.eat(&TokenKind::Comma) {
                break;
            }
        }
        let row_close = cursor.expect(&TokenKind::RBrace, "`}`")?;
        rows.push(ParameterRow {
            name,
            entries,
            span: Span::new(start.start, row_close.end),
        });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
    Ok((rows, closing))
}

fn parse_scalar_value(cursor: &mut Cursor<'_>) -> Result<ScalarValue, ParseError> {
    if matches!(cursor.peek().kind, TokenKind::String(_)) {
        return Ok(ScalarValue::String(cursor.expect_string("scalar value")?));
    }
    if let TokenKind::Text(value) = &cursor.peek().kind {
        let value = value.clone();
        let span = cursor.bump().span;
        return Ok(ScalarValue::Text(TextLiteral { value, span }));
    }
    if matches!(cursor.peek().kind, TokenKind::Number(_)) {
        return Ok(ScalarValue::Number(cursor.expect_number("scalar value")?));
    }
    if cursor.at(&TokenKind::Minus) {
        let minus = cursor.bump().span;
        let number = cursor.expect_number("number after `-`")?;
        let span = minus.join(number.span);
        return Ok(ScalarValue::Number(NumberLiteral::new(
            true,
            number.text,
            span,
        )));
    }
    if cursor.at_word("true") || cursor.at_word("false") {
        return Ok(ScalarValue::Bool(cursor.expect_bool("scalar value")?));
    }
    Err(cursor.error("scalar value"))
}
