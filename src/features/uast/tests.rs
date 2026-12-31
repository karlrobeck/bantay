use rstest::rstest;

use crate::features::uast::catalogue::{Catalogue, FieldInfo, FieldShape, KindConstraint};
use crate::features::uast::error::BuildError;
use crate::features::uast::node::{FieldValue, Kind, Node, Number, Primitive};
use crate::shared::keywords::Keyword;
use crate::shared::language::LanguageId;
use crate::shared::span::{Position, Span};

fn span(
    start_byte: usize,
    start_line: usize,
    start_column: usize,
    end_byte: usize,
    end_line: usize,
    end_column: usize,
) -> Span {
    Span::new(
        Position::new(start_byte, start_line, start_column),
        Position::new(end_byte, end_line, end_column),
    )
}

fn zero_span() -> Span {
    span(0, 1, 1, 0, 1, 1)
}

fn fields_of(kind: Kind) -> Vec<String> {
    Catalogue::fields(kind)
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn assert_fields(kind: Kind, expected: &[&str]) {
    let expected: Vec<String> = expected.iter().map(|field| (*field).to_owned()).collect();
    assert_eq!(
        fields_of(kind),
        expected,
        "catalogue fields for {}",
        kind.as_str()
    );
}

fn identifier_in(language: LanguageId, name: &str) -> Node {
    Node::builder(Kind::Identifier, zero_span(), language)
        .field("name", name)
        .build()
        .expect("identifier should build")
}

fn identifier(name: &str) -> Node {
    identifier_in(LanguageId::Rust, name)
}

fn comment_in(language: LanguageId, kind: &str, text: &str) -> Node {
    Node::builder(Kind::Comment, zero_span(), language)
        .field("kind", kind)
        .field("text", text)
        .build()
        .expect("comment should build")
}

fn comment(kind: &str, text: &str) -> Node {
    comment_in(LanguageId::Rust, kind, text)
}

fn type_reference_in(language: LanguageId, name: &str) -> Node {
    Node::builder(Kind::TypeReference, zero_span(), language)
        .field("name", name)
        .field("type_arguments", Vec::new())
        .build()
        .expect("type reference should build")
}

fn literal_node(language: LanguageId, kind: &str, value: &str) -> Node {
    Node::builder(Kind::Literal, zero_span(), language)
        .field("kind", kind)
        .field("value", value)
        .build()
        .expect("literal should build")
}

fn text_node(language: LanguageId, text: &str) -> Node {
    Node::builder(Kind::Text, zero_span(), language)
        .field("text", text)
        .field("raw", text)
        .field("kind", "text")
        .build()
        .expect("text should build")
}

fn property_node(language: LanguageId) -> Node {
    Node::builder(Kind::Property, zero_span(), language)
        .field("key", identifier_in(language, "key"))
        .field("value", identifier_in(language, "value"))
        .field("shorthand", false)
        .field("computed", false)
        .build()
        .expect("property should build")
}

#[test]
fn every_documented_kind_is_registered_in_order() {
    let expected = [
        "program",
        "block",
        "comment",
        "unknown",
        "function_definition",
        "lambda_expression",
        "parameter",
        "class_definition",
        "interface_definition",
        "struct_definition",
        "enum_definition",
        "enum_member",
        "type_alias",
        "variable_declaration",
        "field_definition",
        "import_statement",
        "import_specifier",
        "export_statement",
        "module_definition",
        "attribute",
        "type_reference",
        "union_type",
        "intersection_type",
        "function_type",
        "object_type",
        "literal_type",
        "tuple_type",
        "type_parameter",
        "expression_statement",
        "return_statement",
        "if_expression",
        "match_expression",
        "match_arm",
        "loop_statement",
        "break_statement",
        "continue_statement",
        "try_statement",
        "catch_clause",
        "throw_statement",
        "try_expression",
        "assignment",
        "identifier",
        "literal",
        "template_string",
        "array_literal",
        "object_literal",
        "property",
        "call_expression",
        "member_expression",
        "index_expression",
        "binary_expression",
        "unary_expression",
        "update_expression",
        "await_expression",
        "yield_expression",
        "new_expression",
        "type_assertion",
        "cast_expression",
        "macro_invocation",
        "identifier_pattern",
        "wildcard_pattern",
        "literal_pattern",
        "tuple_pattern",
        "array_pattern",
        "object_pattern",
        "struct_pattern",
        "rest_pattern",
        "or_pattern",
        "rust_impl_block",
        "jsx_element",
        "jsx_attribute",
        "jsx_expression",
        "document",
        "mapping",
        "entry",
        "sequence",
        "scalar",
        "alias",
        "element",
        "text",
        "processing_instruction",
        "doctype",
    ];
    let actual: Vec<&str> = Kind::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(actual, expected);
    for name in expected {
        let kind = Catalogue::kind(name).expect("documented kind should resolve");
        assert_eq!(kind.as_str(), name);
        assert_eq!(Kind::parse(name), Some(kind));
    }
}

#[test]
fn catalogue_mirrors_structure_kinds() {
    assert_fields(
        Kind::Program,
        &[
            "path: string",
            "language: string",
            "body: list<node>",
            "comments: list<comment>",
        ],
    );
    assert_fields(Kind::Block, &["body: list<node>"]);
    assert_fields(Kind::Comment, &["kind: string", "text: string"]);
    assert_fields(
        Kind::Unknown,
        &[
            "native_kind: string",
            "text: string",
            "children: list<node>",
        ],
    );
}

#[test]
fn catalogue_mirrors_declaration_kinds() {
    assert_fields(
        Kind::FunctionDefinition,
        &[
            "name: identifier | null",
            "parameters: list<parameter>",
            "body: node | null",
            "return_type: node | null",
            "type_parameters: list<type_parameter>",
            "attributes: list<attribute>",
            "visibility: string | null",
            "async: boolean",
            "generator: boolean",
            "style: string",
        ],
    );
    assert_fields(
        Kind::LambdaExpression,
        &[
            "parameters: list<parameter>",
            "body: node",
            "async: boolean",
            "return_type: node | null",
        ],
    );
    assert_fields(
        Kind::Parameter,
        &[
            "pattern: node",
            "type: node | null",
            "default: node | null",
            "variadic: boolean",
            "mutable: boolean",
            "receiver: boolean",
        ],
    );
    assert_fields(
        Kind::ClassDefinition,
        &[
            "name: identifier | null",
            "type_parameters: list<type_parameter>",
            "extends: node | null",
            "implements: list<node>",
            "body: list<node>",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::InterfaceDefinition,
        &[
            "name: identifier | null",
            "type_parameters: list<type_parameter>",
            "extends: list<node>",
            "body: list<node>",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::StructDefinition,
        &[
            "name: identifier | null",
            "type_parameters: list<type_parameter>",
            "fields: list<field_definition>",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::EnumDefinition,
        &[
            "name: identifier | null",
            "type_parameters: list<type_parameter>",
            "members: list<enum_member>",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::EnumMember,
        &[
            "name: identifier",
            "value: node | null",
            "attributes: list<attribute>",
        ],
    );
    assert_fields(
        Kind::TypeAlias,
        &[
            "name: identifier | null",
            "type_parameters: list<type_parameter>",
            "type: node | null",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
}

#[test]
fn catalogue_mirrors_value_and_import_declaration_kinds() {
    assert_fields(
        Kind::VariableDeclaration,
        &[
            "pattern: node",
            "type: node | null",
            "value: node | null",
            "kind: string",
            "mutable: boolean",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::FieldDefinition,
        &[
            "name: identifier",
            "type: node | null",
            "value: node | null",
            "attributes: list<attribute>",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::ImportStatement,
        &[
            "source: string",
            "specifiers: list<import_specifier>",
            "type_only: boolean",
        ],
    );
    assert_fields(
        Kind::ImportSpecifier,
        &["name: string", "alias: string | null"],
    );
    assert_fields(
        Kind::ExportStatement,
        &[
            "declaration: node | null",
            "specifiers: list<string>",
            "source: string | null",
            "default: boolean",
        ],
    );
    assert_fields(
        Kind::ModuleDefinition,
        &[
            "name: identifier",
            "body: block | null",
            "visibility: string | null",
        ],
    );
    assert_fields(
        Kind::Attribute,
        &[
            "name: string",
            "arguments: string | null",
            "syntax: string | null",
            "local_name: string | null",
            "namespace: string | null",
            "value: text | null",
        ],
    );
}

#[test]
fn catalogue_mirrors_type_kinds() {
    assert_fields(
        Kind::TypeReference,
        &["name: string", "type_arguments: list<node>"],
    );
    assert_fields(Kind::UnionType, &["members: list<node>"]);
    assert_fields(Kind::IntersectionType, &["members: list<node>"]);
    assert_fields(
        Kind::FunctionType,
        &["parameters: list<node>", "return_type: node"],
    );
    assert_fields(Kind::ObjectType, &["members: list<field_definition>"]);
    assert_fields(Kind::LiteralType, &["value: string"]);
    assert_fields(Kind::TupleType, &["elements: list<node>"]);
    assert_fields(
        Kind::TypeParameter,
        &[
            "name: identifier",
            "bounds: list<node>",
            "default: node | null",
        ],
    );
}

#[test]
fn catalogue_mirrors_statement_and_expression_kinds() {
    assert_fields(Kind::ExpressionStatement, &["expression: node"]);
    assert_fields(Kind::ReturnStatement, &["value: node | null"]);
    assert_fields(
        Kind::IfExpression,
        &["test: node", "consequent: node", "alternate: node | null"],
    );
    assert_fields(
        Kind::MatchExpression,
        &["subject: node", "arms: list<match_arm>"],
    );
    assert_fields(
        Kind::MatchArm,
        &[
            "pattern: node",
            "guard: node | null",
            "body: node",
            "fallthrough: boolean",
        ],
    );
    assert_fields(
        Kind::LoopStatement,
        &[
            "kind: string",
            "init: node | null",
            "test: node | null",
            "update: node | null",
            "pattern: node | null",
            "iterable: node | null",
            "body: block",
        ],
    );
    assert_fields(Kind::BreakStatement, &["label: identifier | null"]);
    assert_fields(Kind::ContinueStatement, &["label: identifier | null"]);
    assert_fields(
        Kind::TryStatement,
        &[
            "body: block",
            "handler: catch_clause | null",
            "finalizer: block | null",
        ],
    );
    assert_fields(
        Kind::CatchClause,
        &["parameter: node | null", "body: block"],
    );
    assert_fields(Kind::ThrowStatement, &["value: node"]);
    assert_fields(Kind::TryExpression, &["expression: node"]);
    assert_fields(
        Kind::Assignment,
        &["left: node", "operator: string", "right: node"],
    );
}

#[test]
fn catalogue_mirrors_expression_kinds() {
    assert_fields(Kind::Identifier, &["name: string"]);
    assert_fields(Kind::Literal, &["kind: string", "value: string"]);
    assert_fields(Kind::TemplateString, &["parts: list<node>"]);
    assert_fields(Kind::ArrayLiteral, &["elements: list<node>"]);
    assert_fields(
        Kind::ObjectLiteral,
        &["properties: list<property>", "type_name: string | null"],
    );
    assert_fields(
        Kind::Property,
        &[
            "key: node",
            "value: node",
            "shorthand: boolean",
            "computed: boolean",
        ],
    );
    assert_fields(
        Kind::CallExpression,
        &[
            "callee: node",
            "arguments: list<node>",
            "type_arguments: list<node>",
        ],
    );
    assert_fields(
        Kind::MemberExpression,
        &["object: node", "property: node", "optional: boolean"],
    );
    assert_fields(Kind::IndexExpression, &["object: node", "index: node"]);
    assert_fields(
        Kind::BinaryExpression,
        &["operator: string", "left: node", "right: node"],
    );
    assert_fields(
        Kind::UnaryExpression,
        &["operator: string", "operand: node", "prefix: boolean"],
    );
    assert_fields(
        Kind::UpdateExpression,
        &["operator: string", "operand: node", "prefix: boolean"],
    );
    assert_fields(Kind::AwaitExpression, &["expression: node"]);
    assert_fields(Kind::YieldExpression, &["expression: node | null"]);
    assert_fields(
        Kind::NewExpression,
        &[
            "constructor: node",
            "arguments: list<node>",
            "type_arguments: list<node>",
        ],
    );
    assert_fields(Kind::TypeAssertion, &["expression: node", "type: node"]);
    assert_fields(Kind::CastExpression, &["expression: node", "type: node"]);
    assert_fields(
        Kind::MacroInvocation,
        &["name: string", "arguments: string", "delimiter: string"],
    );
}

#[test]
fn catalogue_mirrors_pattern_and_extension_kinds() {
    assert_fields(
        Kind::IdentifierPattern,
        &["name: string", "mutable: boolean"],
    );
    assert_fields(Kind::WildcardPattern, &[]);
    assert_fields(Kind::LiteralPattern, &["literal: node"]);
    assert_fields(Kind::TuplePattern, &["elements: list<node>"]);
    assert_fields(Kind::ArrayPattern, &["elements: list<node>"]);
    assert_fields(
        Kind::ObjectPattern,
        &["properties: list<property>", "rest: node | null"],
    );
    assert_fields(
        Kind::StructPattern,
        &[
            "type_name: string",
            "fields: list<property>",
            "rest: node | null",
        ],
    );
    assert_fields(Kind::RestPattern, &["pattern: node | null"]);
    assert_fields(Kind::OrPattern, &["alternatives: list<node>"]);
    assert_fields(
        Kind::RustImplBlock,
        &[
            "type: node",
            "trait: node | null",
            "body: list<node>",
            "attributes: list<attribute>",
        ],
    );
    assert_fields(
        Kind::JsxElement,
        &[
            "tag: string",
            "attributes: list<jsx_attribute>",
            "children: list<node>",
        ],
    );
    assert_fields(Kind::JsxAttribute, &["name: string", "value: node | null"]);
    assert_fields(Kind::JsxExpression, &["expression: node | null"]);
}

#[test]
fn catalogue_mirrors_document_kinds() {
    assert_fields(
        Kind::Document,
        &[
            "path: string",
            "language: string",
            "body: list<node>",
            "comments: list<comment>",
        ],
    );
    assert_fields(
        Kind::Mapping,
        &[
            "entries: list<entry>",
            "anchor: string | null",
            "tag: string | null",
        ],
    );
    assert_fields(Kind::Entry, &["key: node", "value: node"]);
    assert_fields(
        Kind::Sequence,
        &[
            "items: list<node>",
            "anchor: string | null",
            "tag: string | null",
        ],
    );
    assert_fields(
        Kind::Scalar,
        &[
            "kind: string",
            "value: string",
            "raw: string",
            "anchor: string | null",
            "tag: string | null",
        ],
    );
    assert_fields(Kind::Alias, &["name: string"]);
    assert_fields(
        Kind::Element,
        &[
            "name: string",
            "local_name: string",
            "namespace: string | null",
            "attributes: list<attribute>",
            "children: list<node>",
            "implied: boolean",
            "void: boolean",
        ],
    );
    assert_fields(Kind::Text, &["text: string", "raw: string", "kind: string"]);
    assert_fields(
        Kind::ProcessingInstruction,
        &["target: string", "data: string | null"],
    );
    assert_fields(Kind::Doctype, &["text: string"]);
}

#[test]
fn field_lookups_accept_known_fields_and_reject_unknown_ones() {
    assert_eq!(
        Catalogue::kind("call_expression"),
        Some(Kind::CallExpression)
    );
    assert_eq!(Catalogue::kind("CallExpression"), None);
    assert_eq!(Catalogue::kind("not_a_kind"), None);
    assert_eq!(Catalogue::kind(""), None);

    let callee = Catalogue::field(Kind::CallExpression, "callee").expect("callee field");
    assert_eq!(callee.name(), "callee");
    assert_eq!(callee.shape(), FieldShape::Node);
    assert!(!callee.nullable());
    assert_eq!(Catalogue::field(Kind::CallExpression, "native_kind"), None);
    assert_eq!(Catalogue::field(Kind::CallExpression, "bogus"), None);
    assert_eq!(Catalogue::field(Kind::Identifier, "arguments"), None);
    assert_eq!(
        Catalogue::matchable_field(Kind::CallExpression, "bogus"),
        None
    );

    let unknown_kind = Catalogue::field(Kind::Unknown, "native_kind").expect("unknown field");
    assert_eq!(unknown_kind.name(), "native_kind");
    assert_eq!(
        Catalogue::matchable_field(Kind::Unknown, "text"),
        Catalogue::field(Kind::Unknown, "text")
    );
}

#[test]
fn matchable_fields_cover_every_documented_field_and_exclude_envelope_native_kind() {
    for &kind in Kind::ALL {
        let documented = Catalogue::fields(kind);
        let matchable = Catalogue::matchable_fields(kind);
        assert_eq!(
            documented,
            matchable,
            "matchable fields of {}",
            kind.as_str()
        );
        for info in documented {
            assert_eq!(Catalogue::field(kind, info.name()), Some(info));
            assert_eq!(Catalogue::matchable_field(kind, info.name()), Some(info));
            assert!(
                Catalogue::is_known_field_name(info.name()),
                "known-field lookup misses {}",
                info.name()
            );
        }
        let has_native_kind = documented.iter().any(|info| info.name() == "native_kind");
        assert_eq!(
            has_native_kind,
            kind == Kind::Unknown,
            "envelope native_kind must only be matchable on unknown ({})",
            kind.as_str()
        );
    }
}

#[test]
fn contextual_field_names_resolve_including_keyword_spellings() {
    assert!(Keyword::parse("pattern").is_some());
    assert!(Catalogue::is_known_field_name("pattern"));
    assert!(Catalogue::field(Kind::Parameter, "pattern").is_some());
    assert!(Catalogue::field(Kind::MatchArm, "pattern").is_some());
    assert!(Catalogue::field(Kind::IfExpression, "test").is_some());
    assert!(Catalogue::field(Kind::LoopStatement, "test").is_some());
    assert!(Catalogue::is_known_field_name("language"));
    assert!(Catalogue::is_known_field_name("entries"));
    assert!(Catalogue::is_known_field_name("raw"));
    assert!(Catalogue::is_known_field_name("source"));
    assert!(Catalogue::is_known_field_name("default"));
    assert!(!Catalogue::is_known_field_name("bogus"));
    assert!(!Catalogue::is_known_field_name(""));
    assert!(Catalogue::field(Kind::Identifier, "pattern").is_none());
    assert!(!Catalogue::is_known_field_name("Pattern"));
    assert!(!Catalogue::is_known_field_name("Language"));
}

#[test]
fn kind_parse_and_format_round_trip_and_are_case_sensitive() {
    let mut names = std::collections::BTreeSet::new();
    for &kind in Kind::ALL {
        let name = kind.as_str();
        assert_eq!(Kind::parse(name), Some(kind));
        assert!(names.insert(name), "duplicate kind name {name}");
        assert!(
            name.chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'),
            "kind name {name} should be snake_case"
        );
    }
    assert_eq!(Kind::parse("Program"), None);
    assert_eq!(Kind::parse("not_a_kind"), None);
}

#[test]
fn field_shapes_and_info_format_for_diagnostics() {
    assert_eq!(FieldShape::Node.to_string(), "node");
    assert_eq!(FieldShape::NodeList.to_string(), "list<node>");
    assert_eq!(FieldShape::String.to_string(), "string");
    assert_eq!(FieldShape::StringList.to_string(), "list<string>");
    assert_eq!(FieldShape::Number.to_string(), "number");
    assert_eq!(FieldShape::Boolean.to_string(), "boolean");

    let info = FieldInfo {
        name: "count",
        shape: FieldShape::Number,
        nullable: true,
        kind_constraint: KindConstraint::Any,
    };
    assert_eq!(info.name(), "count");
    assert_eq!(info.shape(), FieldShape::Number);
    assert!(info.nullable());
    assert_eq!(info.kind_constraint(), KindConstraint::Any);
    assert_eq!(info.to_string(), "count: number | null");
    assert_eq!(KindConstraint::Any.to_string(), "node");
    assert_eq!(
        KindConstraint::Only(Kind::Identifier).to_string(),
        "identifier"
    );
}

#[test]
fn spans_carry_byte_offsets_and_one_based_scalar_columns() {
    // "é" is 2 bytes and "😀" is 4 bytes: 6 bytes total, 2 Unicode scalar values.
    let unicode_span = span(0, 1, 1, 6, 1, 3);
    let node = Node::builder(Kind::Identifier, unicode_span, LanguageId::TypeScript)
        .field("name", "x")
        .build()
        .expect("identifier");
    assert_eq!(node.span(), unicode_span);
    assert_eq!(node.span().start.offset, 0);
    assert_eq!(node.span().start.line, 1);
    assert_eq!(node.span().start.column, 1);
    assert_eq!(node.span().end.offset, 6);
    assert_eq!(node.span().end.line, 1);
    assert_eq!(node.span().end.column, 3);
    assert_eq!(node.span().to_string(), "1:1-1:3");

    let multiline = span(4, 1, 5, 17, 3, 2);
    let nested = Node::builder(Kind::Comment, multiline, LanguageId::Rust)
        .field("kind", "block")
        .field("text", "/* multi\nline */")
        .build()
        .expect("comment");
    assert_eq!(nested.span().start, Position::new(4, 1, 5));
    assert_eq!(nested.span().end, Position::new(17, 3, 2));
    assert_eq!(nested.span().end.line, 3);
    assert_eq!(nested.span().end.column, 2);
}

#[test]
fn builds_the_documented_call_expression_example() {
    let call_span = span(0, 1, 1, 8, 1, 9);
    let callee = identifier_in(LanguageId::TypeScript, "greet");
    let call = Node::builder(Kind::CallExpression, call_span, LanguageId::TypeScript)
        .native_kind("call_expression")
        .field("callee", callee)
        .field("arguments", Vec::new())
        .field("type_arguments", Vec::new())
        .build()
        .expect("call expression");

    assert_eq!(call.kind(), Kind::CallExpression);
    assert_eq!(call.kind().as_str(), "call_expression");
    assert_eq!(call.span(), call_span);
    assert_eq!(call.language(), LanguageId::TypeScript);
    assert_eq!(call.native_kind(), Some("call_expression"));
    let field_names: Vec<&str> = call.fields().map(|(name, _)| name).collect();
    assert_eq!(field_names, ["callee", "arguments", "type_arguments"]);

    let callee = call.node("callee").expect("callee node");
    assert_eq!(callee.kind(), Kind::Identifier);
    assert_eq!(callee.language(), LanguageId::TypeScript);
    assert_eq!(callee.native_kind(), None);
    assert_eq!(callee.string("name"), Some("greet"));
    assert_eq!(callee.node("name"), None);
    assert_eq!(callee.nodes("name"), None);
    assert_eq!(callee.number("name"), None);
    assert_eq!(callee.boolean("name"), None);
    assert_eq!(callee.primitives("name"), None);
    assert_eq!(callee.string_list("name"), None);
    assert!(!callee.is_null("name"));
    assert!(call.field("callee").is_some());
    assert!(call.nodes("arguments").is_some_and(<[Node]>::is_empty));
    assert!(call.nodes("type_arguments").is_some_and(<[Node]>::is_empty));
    assert_eq!(call.nodes("callee"), None);
    assert_eq!(call.string("callee"), None);
    assert_eq!(call.number("callee"), None);
    assert_eq!(call.boolean("callee"), None);
    assert_eq!(call.primitives("callee"), None);
    assert!(!call.is_null("callee"));
    assert_eq!(call.children().count(), 1);
    let names: Vec<Option<&str>> = call.children().map(|child| child.string("name")).collect();
    assert_eq!(names, [Some("greet")]);
}

#[test]
fn builds_the_documented_unknown_example() {
    let unknown_span = span(0, 1, 1, 22, 1, 23);
    let unknown = Node::builder(Kind::Unknown, unknown_span, LanguageId::Rust)
        .native_kind("macro_definition")
        .field("native_kind", "macro_definition")
        .field("text", "macro_rules! m { ... }")
        .field("children", Vec::new())
        .build()
        .expect("unknown node");
    assert_eq!(unknown.kind(), Kind::Unknown);
    assert_eq!(unknown.native_kind(), Some("macro_definition"));
    assert_eq!(unknown.string("native_kind"), Some("macro_definition"));
    assert_eq!(unknown.string("text"), Some("macro_rules! m { ... }"));
    assert!(unknown.nodes("children").is_some_and(<[Node]>::is_empty));
    assert_eq!(unknown.span().end.offset, 22);
    assert_eq!(unknown.span().end.column, 23);
    assert_eq!(
        Catalogue::matchable_fields(Kind::Unknown)
            .iter()
            .map(|info| info.name())
            .collect::<Vec<_>>(),
        ["native_kind", "text", "children"]
    );
}

#[test]
fn builds_program_document_and_comment_roots() {
    let program = Node::builder(Kind::Program, zero_span(), LanguageId::Rust)
        .field("path", "src/main.rs")
        .field("language", "rust")
        .field("body", vec![identifier("main")])
        .field("comments", vec![comment("line", "// header")])
        .native_kind("source_file")
        .build()
        .expect("program");
    assert_eq!(program.kind(), Kind::Program);
    assert_eq!(program.string("path"), Some("src/main.rs"));
    assert_eq!(program.string("language"), Some("rust"));
    assert_eq!(program.native_kind(), Some("source_file"));
    let body = program.nodes("body").expect("body");
    assert_eq!(body.len(), 1);
    assert_eq!(body[0].string("name"), Some("main"));
    let comments = program.nodes("comments").expect("comments");
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].kind(), Kind::Comment);
    assert_eq!(comments[0].string("kind"), Some("line"));
    assert_eq!(comments[0].string("text"), Some("// header"));
    assert_eq!(program.children().count(), 2);

    let document = Node::builder(Kind::Document, zero_span(), LanguageId::Json)
        .field("path", "config/app.json")
        .field("language", "json")
        .field("body", Vec::new())
        .field("comments", Vec::new())
        .build()
        .expect("document");
    assert_eq!(document.kind(), Kind::Document);
    assert_eq!(document.language(), LanguageId::Json);
    assert_eq!(document.string("path"), Some("config/app.json"));
    assert_eq!(document.string("language"), Some("json"));
    assert!(document.nodes("body").is_some_and(<[Node]>::is_empty));
    assert!(document.nodes("comments").is_some_and(<[Node]>::is_empty));

    let markup_comment = comment("block", "<!-- note -->");
    assert_eq!(markup_comment.string("kind"), Some("block"));
    assert_eq!(markup_comment.string("text"), Some("<!-- note -->"));
}

#[test]
fn typed_accessors_cover_lists_and_security_null() {
    let export = Node::builder(Kind::ExportStatement, zero_span(), LanguageId::TypeScript)
        .string_list("specifiers", ["a", "b"])
        .field("source", "mod")
        .field("default", false)
        .build()
        .expect("export statement");
    assert_eq!(export.string("source"), Some("mod"));
    assert_eq!(export.boolean("default"), Some(false));
    assert_eq!(export.string_list("specifiers"), Some(vec!["a", "b"]));
    let primitives = export.primitives("specifiers").expect("primitives");
    assert_eq!(
        primitives,
        [
            Primitive::String("a".to_owned()),
            Primitive::String("b".to_owned())
        ]
    );
    assert!(export.is_null("declaration"));
    assert_eq!(export.field("declaration"), Some(&FieldValue::Null));
    assert_eq!(export.node("declaration"), None);
    assert_eq!(export.nodes("specifiers"), None);
    assert_eq!(export.string("declaration"), None);
    assert_eq!(export.number("default"), None);
    assert_eq!(export.boolean("specifiers"), None);
    assert_eq!(export.string_list("source"), None);
}

#[test]
fn explicit_null_fields_are_preserved() {
    let returned = Node::builder(Kind::ReturnStatement, zero_span(), LanguageId::TypeScript)
        .field("value", FieldValue::Null)
        .build()
        .expect("return statement");
    assert!(returned.is_null("value"));
    assert_eq!(returned.field("value"), Some(&FieldValue::Null));
}

#[test]
fn omitted_nullable_fields_default_to_null() {
    let returned = Node::builder(Kind::ReturnStatement, zero_span(), LanguageId::Rust)
        .build()
        .expect("return statement");
    assert!(returned.is_null("value"));
    assert_eq!(returned.field("value"), Some(&FieldValue::Null));
    assert_eq!(returned.children().count(), 0);
}

#[test]
fn field_values_convert_from_rust_types() {
    assert_eq!(FieldValue::from("hi"), FieldValue::String("hi".to_owned()));
    assert_eq!(
        FieldValue::from(String::from("hi")),
        FieldValue::String("hi".to_owned())
    );
    assert_eq!(FieldValue::from(true), FieldValue::Boolean(true));
    let number = Number::new(1.5);
    assert_eq!(number.get(), 1.5);
    assert_eq!(FieldValue::from(number), FieldValue::Number(number));
    assert_eq!(
        FieldValue::from(Primitive::Boolean(true)),
        FieldValue::Primitives(vec![Primitive::Boolean(true)])
    );
    let primitives = vec![
        Primitive::String("x".to_owned()),
        Primitive::Number(number),
        Primitive::Null,
    ];
    assert_eq!(
        FieldValue::Primitives(primitives.clone()),
        FieldValue::Primitives(primitives)
    );
    let node = identifier("x");
    assert!(matches!(FieldValue::from(node.clone()), FieldValue::Node(inner) if *inner == node));
    assert_eq!(
        FieldValue::from(vec![node.clone()]),
        FieldValue::Nodes(vec![node])
    );
}

#[test]
fn attribute_builder_accepts_code_and_markup_shapes() {
    let code_attribute = Node::builder(Kind::Attribute, zero_span(), LanguageId::Rust)
        .field("name", "derive")
        .field("arguments", "Debug")
        .field("syntax", "attribute")
        .build()
        .expect("code attribute");
    assert_eq!(code_attribute.string("name"), Some("derive"));
    assert_eq!(code_attribute.string("arguments"), Some("Debug"));
    assert_eq!(code_attribute.string("syntax"), Some("attribute"));
    assert!(code_attribute.is_null("local_name"));
    assert!(code_attribute.is_null("namespace"));
    assert!(code_attribute.is_null("value"));

    let markup_attribute = Node::builder(Kind::Attribute, zero_span(), LanguageId::Xml)
        .field("name", "name")
        .field("local_name", "name")
        .field("namespace", FieldValue::Null)
        .field("value", text_node(LanguageId::Xml, "billing"))
        .build()
        .expect("markup attribute");
    assert_eq!(markup_attribute.string("name"), Some("name"));
    assert_eq!(markup_attribute.string("local_name"), Some("name"));
    assert!(markup_attribute.is_null("namespace"));
    let value = markup_attribute.node("value").expect("attribute value");
    assert_eq!(value.kind(), Kind::Text);
    assert_eq!(value.string("text"), Some("billing"));
    assert_eq!(value.language(), LanguageId::Xml);
    assert!(markup_attribute.is_null("arguments"));
    assert!(markup_attribute.is_null("syntax"));
}

#[test]
fn children_iterates_direct_children_in_catalogue_field_order() {
    // Insert fields in reverse catalogue order: output must still follow the catalogue.
    let call = Node::builder(Kind::CallExpression, zero_span(), LanguageId::TypeScript)
        .field(
            "type_arguments",
            vec![type_reference_in(LanguageId::TypeScript, "T")],
        )
        .field(
            "arguments",
            vec![
                identifier_in(LanguageId::TypeScript, "a"),
                identifier_in(LanguageId::TypeScript, "b"),
            ],
        )
        .field("callee", identifier_in(LanguageId::TypeScript, "greet"))
        .build()
        .expect("call expression");
    let field_names: Vec<&str> = call.fields().map(|(name, _)| name).collect();
    assert_eq!(field_names, ["callee", "arguments", "type_arguments"]);
    let children: Vec<&Node> = call.children().collect();
    assert_eq!(children.len(), 4);
    assert_eq!(children[0].string("name"), Some("greet"));
    assert_eq!(children[1].string("name"), Some("a"));
    assert_eq!(children[2].string("name"), Some("b"));
    assert_eq!(children[3].kind(), Kind::TypeReference);
    assert_eq!(children[3].string("name"), Some("T"));

    let leaf = identifier("x");
    assert_eq!(leaf.children().count(), 0);
    let empty_call = Node::builder(Kind::CallExpression, zero_span(), LanguageId::TypeScript)
        .field("callee", identifier_in(LanguageId::TypeScript, "greet"))
        .field("arguments", Vec::new())
        .field("type_arguments", Vec::new())
        .build()
        .expect("call expression");
    assert_eq!(empty_call.children().count(), 1);

    // A node-list field precedes a node field in ObjectPattern (properties then rest).
    let pattern = Node::builder(Kind::ObjectPattern, zero_span(), LanguageId::Rust)
        .field("properties", vec![property_node(LanguageId::Rust)])
        .field("rest", identifier("rest"))
        .build()
        .expect("object pattern");
    let kinds: Vec<Kind> = pattern.children().map(Node::kind).collect();
    assert_eq!(kinds, [Kind::Property, Kind::Identifier]);
}

#[test]
fn children_are_direct_only_and_do_not_descend() {
    let inner = identifier_in(LanguageId::Rust, "inner");
    let statement = Node::builder(Kind::ExpressionStatement, zero_span(), LanguageId::Rust)
        .field("expression", inner)
        .build()
        .expect("expression statement");
    let program = Node::builder(Kind::Program, zero_span(), LanguageId::Rust)
        .field("path", "src/main.rs")
        .field("language", "rust")
        .field("body", vec![statement])
        .field(
            "comments",
            vec![comment_in(LanguageId::Rust, "line", "// x")],
        )
        .build()
        .expect("program");
    let kinds: Vec<Kind> = program.children().map(Node::kind).collect();
    assert_eq!(kinds, [Kind::ExpressionStatement, Kind::Comment]);
}

#[test]
fn builder_reports_unknown_field() {
    let error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .field("bogus", "x")
        .build()
        .expect_err("unknown field");
    assert_eq!(
        error,
        BuildError::UnknownField {
            kind: Kind::Identifier,
            field: "bogus".to_owned(),
        }
    );
    assert_eq!(
        error.to_string(),
        "unknown field `bogus` on `identifier` node"
    );
}

#[test]
fn builder_rejects_envelope_native_kind_as_a_core_field() {
    for kind in [Kind::Identifier, Kind::CallExpression] {
        let error = Node::builder(kind, zero_span(), LanguageId::Rust)
            .field("native_kind", "raw")
            .build()
            .expect_err("core nodes do not expose native_kind as a field");
        assert_eq!(
            error,
            BuildError::UnknownField {
                kind,
                field: "native_kind".to_owned(),
            }
        );
        assert_eq!(
            error.to_string(),
            format!("unknown field `native_kind` on `{}` node", kind.as_str())
        );
    }
}

#[test]
fn builder_reports_duplicate_field() {
    let error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .field("name", "a")
        .field("name", "b")
        .build()
        .expect_err("duplicate field");
    assert_eq!(
        error,
        BuildError::DuplicateField {
            kind: Kind::Identifier,
            field: "name",
        }
    );
    assert_eq!(
        error.to_string(),
        "duplicate field `name` on `identifier` node"
    );
}

#[test]
fn builder_reports_wrong_shape_and_rejects_null_for_required_fields() {
    let error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .field("name", true)
        .build()
        .expect_err("wrong shape");
    assert_eq!(
        error,
        BuildError::WrongShape {
            kind: Kind::Identifier,
            field: "name",
            expected: *Catalogue::field(Kind::Identifier, "name").expect("name field"),
        }
    );
    assert_eq!(
        error.to_string(),
        "field `name` on `identifier` node expects string"
    );

    let null_error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .field("name", FieldValue::Null)
        .build()
        .expect_err("null required field");
    assert_eq!(
        null_error,
        BuildError::WrongShape {
            kind: Kind::Identifier,
            field: "name",
            expected: *Catalogue::field(Kind::Identifier, "name").expect("name field"),
        }
    );
    assert_eq!(
        null_error.to_string(),
        "field `name` on `identifier` node expects string"
    );

    let nullable_error = Node::builder(Kind::ClassDefinition, zero_span(), LanguageId::TypeScript)
        .field("name", true)
        .field("type_parameters", Vec::<Node>::new())
        .field("implements", Vec::<Node>::new())
        .field("body", Vec::<Node>::new())
        .field("attributes", Vec::<Node>::new())
        .build()
        .expect_err("wrong nullable shape");
    assert_eq!(
        nullable_error,
        BuildError::WrongShape {
            kind: Kind::ClassDefinition,
            field: "name",
            expected: *Catalogue::field(Kind::ClassDefinition, "name").expect("name field"),
        }
    );
    assert_eq!(
        nullable_error.to_string(),
        "field `name` on `class_definition` node expects identifier | null"
    );

    let string_list_error =
        Node::builder(Kind::ExportStatement, zero_span(), LanguageId::TypeScript)
            .field(
                "specifiers",
                FieldValue::Primitives(vec![Primitive::Boolean(true)]),
            )
            .field("default", false)
            .build()
            .expect_err("non-string primitive in string list");
    assert_eq!(
        string_list_error,
        BuildError::WrongShape {
            kind: Kind::ExportStatement,
            field: "specifiers",
            expected: *Catalogue::field(Kind::ExportStatement, "specifiers")
                .expect("specifiers field"),
        }
    );
    assert_eq!(
        string_list_error.to_string(),
        "field `specifiers` on `export_statement` node expects list<string>"
    );
}

#[test]
fn builder_reports_missing_required_field() {
    let error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .build()
        .expect_err("missing field");
    assert_eq!(
        error,
        BuildError::MissingField {
            kind: Kind::Identifier,
            field: "name",
        }
    );
    assert_eq!(
        error.to_string(),
        "missing required field `name` on `identifier` node"
    );
}

#[test]
fn builder_keeps_first_field_error() {
    let error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .field("bogus", "x")
        .field("name", true)
        .build()
        .expect_err("first error");
    assert_eq!(
        error,
        BuildError::UnknownField {
            kind: Kind::Identifier,
            field: "bogus".to_owned(),
        }
    );
}

#[rstest]
#[case(LanguageId::Rust)]
#[case(LanguageId::TypeScript)]
#[case(LanguageId::JavaScript)]
#[case(LanguageId::Json)]
#[case(LanguageId::Yaml)]
#[case(LanguageId::Toml)]
#[case(LanguageId::Xml)]
#[case(LanguageId::Html)]
fn every_language_can_be_carried_on_a_node(#[case] language: LanguageId) {
    let node = Node::builder(Kind::Comment, zero_span(), language)
        .field("kind", "line")
        .field("text", "// x")
        .build()
        .expect("comment");
    assert_eq!(node.language(), language);
}

#[test]
fn catalogue_exposes_documented_kind_constraints() {
    let comments = Catalogue::field(Kind::Program, "comments").expect("comments");
    assert_eq!(
        comments.kind_constraint(),
        KindConstraint::Only(Kind::Comment)
    );
    assert_eq!(comments.to_string(), "comments: list<comment>");

    let name = Catalogue::field(Kind::FunctionDefinition, "name").expect("name");
    assert_eq!(
        name.kind_constraint(),
        KindConstraint::Only(Kind::Identifier)
    );
    assert!(name.nullable());
    assert_eq!(name.to_string(), "name: identifier | null");

    let parameters = Catalogue::field(Kind::FunctionDefinition, "parameters").expect("parameters");
    assert_eq!(
        parameters.kind_constraint(),
        KindConstraint::Only(Kind::Parameter)
    );
    let members = Catalogue::field(Kind::ObjectType, "members").expect("members");
    assert_eq!(
        members.kind_constraint(),
        KindConstraint::Only(Kind::FieldDefinition)
    );
    let attributes = Catalogue::field(Kind::Element, "attributes").expect("attributes");
    assert_eq!(
        attributes.kind_constraint(),
        KindConstraint::Only(Kind::Attribute)
    );
    let value = Catalogue::field(Kind::Attribute, "value").expect("value");
    assert_eq!(value.kind_constraint(), KindConstraint::Only(Kind::Text));
    let callee = Catalogue::field(Kind::CallExpression, "callee").expect("callee");
    assert_eq!(callee.kind_constraint(), KindConstraint::Any);
    let body = Catalogue::field(Kind::FunctionDefinition, "body").expect("body");
    assert_eq!(body.kind_constraint(), KindConstraint::Any);

    // The registry exposes attribute as a nullable family union; the builder owns family rules.
    let syntax = Catalogue::field(Kind::Attribute, "syntax").expect("syntax");
    let local_name = Catalogue::field(Kind::Attribute, "local_name").expect("local_name");
    assert!(syntax.nullable());
    assert!(local_name.nullable());
}

#[test]
fn builder_rejects_child_nodes_outside_the_documented_kind_constraint() {
    let program = Node::builder(Kind::Program, zero_span(), LanguageId::Rust)
        .field("path", "src/main.rs")
        .field("language", "rust")
        .field("body", Vec::new())
        .field("comments", vec![identifier("not_a_comment")])
        .build()
        .expect_err("comments must be comment nodes");
    assert_eq!(
        program,
        BuildError::WrongShape {
            kind: Kind::Program,
            field: "comments",
            expected: *Catalogue::field(Kind::Program, "comments").expect("comments field"),
        }
    );
    assert_eq!(
        program.to_string(),
        "field `comments` on `program` node expects list<comment>"
    );

    let name = Node::builder(Kind::FunctionDefinition, zero_span(), LanguageId::Rust)
        .field("name", literal_node(LanguageId::Rust, "string", "x"))
        .build()
        .expect_err("name must be an identifier");
    assert_eq!(
        name,
        BuildError::WrongShape {
            kind: Kind::FunctionDefinition,
            field: "name",
            expected: *Catalogue::field(Kind::FunctionDefinition, "name").expect("name field"),
        }
    );
    assert_eq!(
        name.to_string(),
        "field `name` on `function_definition` node expects identifier | null"
    );

    let element = Node::builder(Kind::Element, zero_span(), LanguageId::Xml)
        .field("name", "service")
        .field("local_name", "service")
        .field("attributes", vec![identifier("not_an_attribute")])
        .field("children", Vec::new())
        .field("implied", false)
        .field("void", false)
        .build()
        .expect_err("attributes must be attribute nodes");
    assert_eq!(
        element,
        BuildError::WrongShape {
            kind: Kind::Element,
            field: "attributes",
            expected: *Catalogue::field(Kind::Element, "attributes").expect("attributes field"),
        }
    );

    let pattern = Node::builder(Kind::ObjectPattern, zero_span(), LanguageId::TypeScript)
        .field("properties", vec![identifier("not_a_property")])
        .build()
        .expect_err("properties must be property nodes");
    assert_eq!(
        pattern,
        BuildError::WrongShape {
            kind: Kind::ObjectPattern,
            field: "properties",
            expected: *Catalogue::field(Kind::ObjectPattern, "properties")
                .expect("properties field"),
        }
    );
}

#[test]
fn builder_list_kind_constraints_require_every_element_to_match() {
    let mixed_comments = Node::builder(Kind::Program, zero_span(), LanguageId::Rust)
        .field("path", "src/main.rs")
        .field("language", "rust")
        .field("body", Vec::new())
        .field(
            "comments",
            vec![
                comment_in(LanguageId::Rust, "line", "// ok"),
                identifier("bad"),
            ],
        )
        .build()
        .expect_err("all elements of a list constraint must match");
    assert_eq!(
        mixed_comments,
        BuildError::WrongShape {
            kind: Kind::Program,
            field: "comments",
            expected: *Catalogue::field(Kind::Program, "comments").expect("comments field"),
        }
    );

    let valid_attribute = Node::builder(Kind::Attribute, zero_span(), LanguageId::Xml)
        .field("name", "a")
        .field("local_name", "a")
        .build()
        .expect("markup attribute");
    let mixed_attributes = Node::builder(Kind::Element, zero_span(), LanguageId::Xml)
        .field("name", "service")
        .field("local_name", "service")
        .field(
            "attributes",
            vec![valid_attribute, identifier_in(LanguageId::Xml, "bad")],
        )
        .field("children", Vec::new())
        .field("implied", false)
        .field("void", false)
        .build()
        .expect_err("all attribute elements must be attribute nodes");
    assert_eq!(
        mixed_attributes,
        BuildError::WrongShape {
            kind: Kind::Element,
            field: "attributes",
            expected: *Catalogue::field(Kind::Element, "attributes").expect("attributes field"),
        }
    );

    // Correct child kinds still build.
    let function = Node::builder(Kind::FunctionDefinition, zero_span(), LanguageId::Rust)
        .field("name", identifier("greet"))
        .field("parameters", Vec::new())
        .field("type_parameters", Vec::new())
        .field("attributes", Vec::new())
        .field("async", false)
        .field("generator", false)
        .field("style", "function")
        .build()
        .expect("valid function");
    assert_eq!(function.kind(), Kind::FunctionDefinition);
    assert!(function.is_null("body"));
}

#[test]
fn builder_shape_matrix_rejects_every_wrong_field_shape() {
    let node_field = Catalogue::field(Kind::Identifier, "name").expect("name field");
    let error = Node::builder(Kind::Identifier, zero_span(), LanguageId::Rust)
        .field("name", identifier("x"))
        .build()
        .expect_err("string field given node");
    assert_eq!(
        error,
        BuildError::WrongShape {
            kind: Kind::Identifier,
            field: "name",
            expected: *node_field,
        }
    );

    let list_field = Catalogue::field(Kind::CallExpression, "arguments").expect("arguments");
    for (label, value) in [
        (
            "node",
            FieldValue::from(identifier_in(LanguageId::Rust, "x")),
        ),
        ("string", FieldValue::from("x")),
        ("boolean", FieldValue::from(true)),
    ] {
        let error = Node::builder(Kind::CallExpression, zero_span(), LanguageId::Rust)
            .field("callee", identifier("f"))
            .field("arguments", value)
            .field("type_arguments", Vec::new())
            .build()
            .expect_err(label);
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::CallExpression,
                field: "arguments",
                expected: *list_field,
            }
        );
    }
    for value in [
        FieldValue::Nodes(vec![identifier("f")]),
        FieldValue::from("x"),
        FieldValue::from(true),
    ] {
        let error = Node::builder(Kind::ReturnStatement, zero_span(), LanguageId::Rust)
            .field("value", value)
            .build()
            .expect_err("node field given non-node");
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::ReturnStatement,
                field: "value",
                expected: *Catalogue::field(Kind::ReturnStatement, "value").expect("value field"),
            }
        );
    }
}

#[test]
fn builder_shape_matrix_rejects_wrong_string_list_shapes() {
    let string_list_field =
        Catalogue::field(Kind::ExportStatement, "specifiers").expect("specifiers");
    for value in [
        FieldValue::Nodes(vec![identifier("x")]),
        FieldValue::String("x".to_owned()),
        FieldValue::Boolean(true),
    ] {
        let error = Node::builder(Kind::ExportStatement, zero_span(), LanguageId::Rust)
            .field("specifiers", value)
            .field("default", false)
            .build()
            .expect_err("string list field given wrong shape");
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::ExportStatement,
                field: "specifiers",
                expected: *string_list_field,
            }
        );
    }
    let numeric_primitive = Node::builder(Kind::ExportStatement, zero_span(), LanguageId::Rust)
        .field(
            "specifiers",
            FieldValue::Primitives(vec![Primitive::Number(Number::new(1.0))]),
        )
        .field("default", false)
        .build()
        .expect_err("numeric primitive in string list");
    assert_eq!(
        numeric_primitive,
        BuildError::WrongShape {
            kind: Kind::ExportStatement,
            field: "specifiers",
            expected: *string_list_field,
        }
    );
    for primitives in [
        vec![Primitive::Null],
        vec![Primitive::String("ok".to_owned()), Primitive::Boolean(true)],
    ] {
        let error = Node::builder(Kind::ExportStatement, zero_span(), LanguageId::Rust)
            .field("specifiers", FieldValue::Primitives(primitives))
            .field("default", false)
            .build()
            .expect_err("non-string primitive in string list");
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::ExportStatement,
                field: "specifiers",
                expected: *string_list_field,
            }
        );
    }
}

#[test]
fn builder_shape_matrix_rejects_wrong_boolean_node_and_nullable_shapes() {
    let boolean_field = Catalogue::field(Kind::FunctionDefinition, "async").expect("async");
    for value in [FieldValue::from("yes"), FieldValue::Null] {
        let error = Node::builder(Kind::FunctionDefinition, zero_span(), LanguageId::Rust)
            .field("async", value)
            .build()
            .expect_err("boolean field given wrong shape");
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::FunctionDefinition,
                field: "async",
                expected: *boolean_field,
            }
        );
    }

    for value in [FieldValue::Null, FieldValue::Nodes(Vec::new())] {
        let error = Node::builder(Kind::CallExpression, zero_span(), LanguageId::Rust)
            .field("callee", value)
            .build()
            .expect_err("required node field given wrong shape");
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::CallExpression,
                field: "callee",
                expected: *Catalogue::field(Kind::CallExpression, "callee").expect("callee field"),
            }
        );
    }
    for value in [FieldValue::Null, FieldValue::String("x".to_owned())] {
        let error = Node::builder(Kind::CallExpression, zero_span(), LanguageId::Rust)
            .field("callee", identifier("f"))
            .field("arguments", value)
            .build()
            .expect_err("required node list field given wrong shape");
        assert_eq!(
            error,
            BuildError::WrongShape {
                kind: Kind::CallExpression,
                field: "arguments",
                expected: *Catalogue::field(Kind::CallExpression, "arguments")
                    .expect("arguments field"),
            }
        );
    }

    let visibility = Catalogue::field(Kind::ClassDefinition, "visibility").expect("visibility");
    let error = Node::builder(Kind::ClassDefinition, zero_span(), LanguageId::TypeScript)
        .field("type_parameters", Vec::new())
        .field("implements", Vec::new())
        .field("body", Vec::new())
        .field("attributes", Vec::new())
        .field("visibility", FieldValue::Boolean(true))
        .build()
        .expect_err("nullable string field given boolean");
    assert_eq!(
        error,
        BuildError::WrongShape {
            kind: Kind::ClassDefinition,
            field: "visibility",
            expected: *visibility,
        }
    );
}

#[test]
fn zero_field_kinds_build_and_partial_nodes_report_the_first_missing_field() {
    let wildcard = Node::builder(Kind::WildcardPattern, zero_span(), LanguageId::Rust)
        .build()
        .expect("wildcard pattern");
    assert_eq!(wildcard.fields().count(), 0);
    assert_eq!(wildcard.children().count(), 0);
    assert!(wildcard.field("anything").is_none());

    let error = Node::builder(Kind::FunctionDefinition, zero_span(), LanguageId::Rust)
        .field("name", identifier("f"))
        .field("async", false)
        .field("generator", false)
        .field("style", "function")
        .build()
        .expect_err("missing parameters");
    assert_eq!(
        error,
        BuildError::MissingField {
            kind: Kind::FunctionDefinition,
            field: "parameters",
        }
    );
}

#[test]
fn unknown_native_kind_field_and_envelope_must_agree() {
    // Field only: envelope metadata remains optional.
    let field_only = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .field("native_kind", "raw")
        .field("text", "x")
        .field("children", Vec::new())
        .build()
        .expect("field-only unknown");
    assert_eq!(field_only.native_kind(), None);
    assert_eq!(field_only.string("native_kind"), Some("raw"));

    // Envelope first then explicit matching field (documented example order).
    let envelope_first = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .native_kind("macro_definition")
        .field("native_kind", "macro_definition")
        .field("text", "macro_rules! m { ... }")
        .field("children", Vec::new())
        .build()
        .expect("envelope-first unknown");
    assert_eq!(envelope_first.native_kind(), Some("macro_definition"));
    assert_eq!(
        envelope_first.string("native_kind"),
        Some("macro_definition")
    );

    // Envelope only auto-fills the matchable field at build time.
    let auto_filled = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .native_kind("macro_definition")
        .field("text", "macro_rules! m { ... }")
        .field("children", Vec::new())
        .build()
        .expect("auto-filled native_kind field");
    assert_eq!(auto_filled.native_kind(), Some("macro_definition"));
    assert_eq!(auto_filled.string("native_kind"), Some("macro_definition"));

    // Repeated envelope calls use the final value.
    let repeated = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .native_kind("first")
        .native_kind("second")
        .field("text", "x")
        .field("children", Vec::new())
        .build()
        .expect("repeated envelope calls");
    assert_eq!(repeated.native_kind(), Some("second"));
    assert_eq!(repeated.string("native_kind"), Some("second"));

    // Field first then explicit matching envelope.
    let field_first = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .field("native_kind", "raw")
        .field("text", "x")
        .field("children", Vec::new())
        .native_kind("raw")
        .build()
        .expect("field-first unknown");
    assert_eq!(field_first.native_kind(), Some("raw"));
    assert_eq!(field_first.string("native_kind"), Some("raw"));

    let expected_mismatch = BuildError::NativeKindMismatch {
        kind: Kind::Unknown,
        envelope: "envelope".to_owned(),
        field: "field".to_owned(),
    };
    let envelope_first_mismatch = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .native_kind("envelope")
        .field("native_kind", "field")
        .field("text", "x")
        .field("children", Vec::new())
        .build()
        .expect_err("envelope-first mismatch");
    assert_eq!(envelope_first_mismatch, expected_mismatch);
    assert_eq!(
        envelope_first_mismatch.to_string(),
        "envelope native_kind `envelope` disagrees with field `native_kind` `field` on `unknown` node"
    );

    let field_first_mismatch = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .field("native_kind", "field")
        .field("text", "x")
        .field("children", Vec::new())
        .native_kind("envelope")
        .build()
        .expect_err("field-first mismatch");
    assert_eq!(field_first_mismatch, expected_mismatch);
    assert_eq!(
        field_first_mismatch.to_string(),
        "envelope native_kind `envelope` disagrees with field `native_kind` `field` on `unknown` node"
    );

    let neither = Node::builder(Kind::Unknown, zero_span(), LanguageId::Rust)
        .field("text", "x")
        .field("children", Vec::new())
        .build()
        .expect_err("neither envelope nor field native_kind");
    assert_eq!(
        neither,
        BuildError::MissingField {
            kind: Kind::Unknown,
            field: "native_kind",
        }
    );
}

#[test]
fn root_language_fields_and_child_languages_must_match_the_envelope() {
    let root = Node::builder(Kind::Program, zero_span(), LanguageId::Rust)
        .field("path", "src/main.rs")
        .field("language", "typescript")
        .field("body", Vec::new())
        .field("comments", Vec::new())
        .build()
        .expect_err("root language mismatch");
    assert_eq!(
        root,
        BuildError::LanguageMismatch {
            kind: Kind::Program,
            envelope: LanguageId::Rust,
            field: "typescript".to_owned(),
        }
    );
    assert_eq!(
        root.to_string(),
        "`language` field \"typescript\" disagrees with envelope language `rust` on `program` node"
    );

    let document = Node::builder(Kind::Document, zero_span(), LanguageId::Json)
        .field("path", "config/app.json")
        .field("language", "yaml")
        .field("body", Vec::new())
        .field("comments", Vec::new())
        .build()
        .expect_err("document language mismatch");
    assert_eq!(
        document,
        BuildError::LanguageMismatch {
            kind: Kind::Document,
            envelope: LanguageId::Json,
            field: "yaml".to_owned(),
        }
    );

    let child = Node::builder(Kind::CallExpression, zero_span(), LanguageId::TypeScript)
        .field("callee", identifier("greet"))
        .field("arguments", Vec::new())
        .field("type_arguments", Vec::new())
        .build()
        .expect_err("child language mismatch");
    assert_eq!(
        child,
        BuildError::ChildLanguageMismatch {
            expected: LanguageId::TypeScript,
            found: LanguageId::Rust,
        }
    );
    assert_eq!(
        child.to_string(),
        "child node language `rust` does not match parent language `typescript`"
    );

    let list_child = Node::builder(Kind::Program, zero_span(), LanguageId::Rust)
        .field("path", "src/main.rs")
        .field("language", "rust")
        .field("body", vec![identifier_in(LanguageId::TypeScript, "bad")])
        .field("comments", Vec::new())
        .build()
        .expect_err("node-list child language mismatch");
    assert_eq!(
        list_child,
        BuildError::ChildLanguageMismatch {
            expected: LanguageId::Rust,
            found: LanguageId::TypeScript,
        }
    );
}

#[test]
fn attribute_fields_are_validated_per_language_family() {
    let missing_syntax = Node::builder(Kind::Attribute, zero_span(), LanguageId::Rust)
        .field("name", "derive")
        .build()
        .expect_err("code attribute requires syntax");
    assert_eq!(
        missing_syntax,
        BuildError::MissingField {
            kind: Kind::Attribute,
            field: "syntax",
        }
    );
    assert_eq!(
        missing_syntax.to_string(),
        "missing required field `syntax` on `attribute` node"
    );

    let code_forbidden = [
        ("local_name", FieldValue::from("x")),
        ("namespace", FieldValue::from("ns")),
        (
            "value",
            FieldValue::Node(Box::new(text_node(LanguageId::Rust, "v"))),
        ),
    ];
    for (field, value) in code_forbidden {
        let error = Node::builder(Kind::Attribute, zero_span(), LanguageId::TypeScript)
            .field("name", "decorator")
            .field("syntax", "decorator")
            .field(field, value)
            .build()
            .expect_err("code attribute forbids markup fields");
        assert_eq!(
            error,
            BuildError::FieldNotForFamily {
                kind: Kind::Attribute,
                field,
                language: LanguageId::TypeScript,
            }
        );
        assert_eq!(
            error.to_string(),
            format!("field `{field}` is not valid on `attribute` node for `typescript` language")
        );
    }
}

#[test]
fn markup_and_data_attribute_family_rules_are_enforced() {
    let missing_local_name = Node::builder(Kind::Attribute, zero_span(), LanguageId::Xml)
        .field("name", "href")
        .build()
        .expect_err("markup attribute requires local_name");
    assert_eq!(
        missing_local_name,
        BuildError::MissingField {
            kind: Kind::Attribute,
            field: "local_name",
        }
    );
    assert_eq!(
        missing_local_name.to_string(),
        "missing required field `local_name` on `attribute` node"
    );

    for field in ["arguments", "syntax"] {
        let error = Node::builder(Kind::Attribute, zero_span(), LanguageId::Html)
            .field("name", "href")
            .field("local_name", "href")
            .field(field, "x")
            .build()
            .expect_err("markup attribute forbids code fields");
        assert_eq!(
            error,
            BuildError::FieldNotForFamily {
                kind: Kind::Attribute,
                field,
                language: LanguageId::Html,
            }
        );
        assert_eq!(
            error.to_string(),
            format!("field `{field}` is not valid on `attribute` node for `html` language")
        );
    }

    for language in [LanguageId::Json, LanguageId::Yaml, LanguageId::Toml] {
        let error = Node::builder(Kind::Attribute, zero_span(), language)
            .field("name", "x")
            .field("syntax", "attribute")
            .build()
            .expect_err("data languages do not have attributes");
        assert_eq!(
            error,
            BuildError::InvalidKindForLanguage {
                kind: Kind::Attribute,
                language,
            }
        );
        assert_eq!(
            error.to_string(),
            format!("`attribute` node is not valid for `{language}` language")
        );
    }

    let wrong_value = Node::builder(Kind::Attribute, zero_span(), LanguageId::Xml)
        .field("name", "href")
        .field("local_name", "href")
        .field("value", identifier_in(LanguageId::Xml, "not_text"))
        .build()
        .expect_err("markup attribute value must be text");
    assert_eq!(
        wrong_value,
        BuildError::WrongShape {
            kind: Kind::Attribute,
            field: "value",
            expected: *Catalogue::field(Kind::Attribute, "value").expect("value field"),
        }
    );
}

#[test]
fn accessors_return_none_for_unknown_fields() {
    let node = identifier("x");
    assert!(node.field("missing").is_none());
    assert!(node.node("missing").is_none());
    assert!(node.nodes("missing").is_none());
    assert!(node.string("missing").is_none());
    assert!(node.number("missing").is_none());
    assert!(node.boolean("missing").is_none());
    assert!(node.primitives("missing").is_none());
    assert!(node.string_list("missing").is_none());
    assert!(!node.is_null("missing"));
}

#[test]
fn uast_0_2_catalogue_has_no_numeric_fields() {
    for &kind in Kind::ALL {
        for info in Catalogue::fields(kind) {
            assert_ne!(
                info.shape(),
                FieldShape::Number,
                "{}:{}",
                kind.as_str(),
                info.name()
            );
        }
    }
    let number = Number::new(2.5);
    assert_eq!(number.get(), 2.5);
    assert_eq!(
        FieldValue::Number(number),
        FieldValue::Number(Number::new(2.5))
    );
}
