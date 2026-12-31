//! UAST node envelope, kinds, field values, and catalogue-checked builders.

use crate::features::uast::catalogue::{Catalogue, FieldInfo, FieldShape};
use crate::features::uast::error::BuildError;
use crate::shared::language::LanguageId;
use crate::shared::span::Span;

macro_rules! define_kinds {
    ($( $variant:ident => $name:literal ),+ $(,)?) => {
        /// Every node kind of the UAST 0.2 catalogue, including extension kinds.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Kind {
            $( $variant ),+
        }

        impl Kind {
            /// Every catalogue kind in documentation order.
            pub const ALL: &'static [Self] = &[ $( Self::$variant ),+ ];

            /// Returns the `snake_case` UAST kind name.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $name ),+
                }
            }

            /// Parses a case-sensitive kind name.
            pub fn parse(text: &str) -> Option<Self> {
                let kind = match text {
                    $( $name => Self::$variant, )+
                    _ => return None,
                };
                Some(kind)
            }
        }
    };
}

define_kinds! {
    Program => "program",
    Block => "block",
    Comment => "comment",
    Unknown => "unknown",
    FunctionDefinition => "function_definition",
    LambdaExpression => "lambda_expression",
    Parameter => "parameter",
    ClassDefinition => "class_definition",
    InterfaceDefinition => "interface_definition",
    StructDefinition => "struct_definition",
    EnumDefinition => "enum_definition",
    EnumMember => "enum_member",
    TypeAlias => "type_alias",
    VariableDeclaration => "variable_declaration",
    FieldDefinition => "field_definition",
    ImportStatement => "import_statement",
    ImportSpecifier => "import_specifier",
    ExportStatement => "export_statement",
    ModuleDefinition => "module_definition",
    Attribute => "attribute",
    TypeReference => "type_reference",
    UnionType => "union_type",
    IntersectionType => "intersection_type",
    FunctionType => "function_type",
    ObjectType => "object_type",
    LiteralType => "literal_type",
    TupleType => "tuple_type",
    TypeParameter => "type_parameter",
    ExpressionStatement => "expression_statement",
    ReturnStatement => "return_statement",
    IfExpression => "if_expression",
    MatchExpression => "match_expression",
    MatchArm => "match_arm",
    LoopStatement => "loop_statement",
    BreakStatement => "break_statement",
    ContinueStatement => "continue_statement",
    TryStatement => "try_statement",
    CatchClause => "catch_clause",
    ThrowStatement => "throw_statement",
    TryExpression => "try_expression",
    Assignment => "assignment",
    Identifier => "identifier",
    Literal => "literal",
    TemplateString => "template_string",
    ArrayLiteral => "array_literal",
    ObjectLiteral => "object_literal",
    Property => "property",
    CallExpression => "call_expression",
    MemberExpression => "member_expression",
    IndexExpression => "index_expression",
    BinaryExpression => "binary_expression",
    UnaryExpression => "unary_expression",
    UpdateExpression => "update_expression",
    AwaitExpression => "await_expression",
    YieldExpression => "yield_expression",
    NewExpression => "new_expression",
    TypeAssertion => "type_assertion",
    CastExpression => "cast_expression",
    MacroInvocation => "macro_invocation",
    IdentifierPattern => "identifier_pattern",
    WildcardPattern => "wildcard_pattern",
    LiteralPattern => "literal_pattern",
    TuplePattern => "tuple_pattern",
    ArrayPattern => "array_pattern",
    ObjectPattern => "object_pattern",
    StructPattern => "struct_pattern",
    RestPattern => "rest_pattern",
    OrPattern => "or_pattern",
    RustImplBlock => "rust_impl_block",
    JsxElement => "jsx_element",
    JsxAttribute => "jsx_attribute",
    JsxExpression => "jsx_expression",
    Document => "document",
    Mapping => "mapping",
    Entry => "entry",
    Sequence => "sequence",
    Scalar => "scalar",
    Alias => "alias",
    Element => "element",
    Text => "text",
    ProcessingInstruction => "processing_instruction",
    Doctype => "doctype",
}

/// A JSON-compatible number field value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number(f64);

impl Number {
    /// Wraps a numeric value.
    pub const fn new(value: f64) -> Self {
        Self(value)
    }

    /// Returns the wrapped value.
    pub const fn get(self) -> f64 {
        self.0
    }
}

/// A primitive value inside a `list of primitives` field.
#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    /// A UTF-8 string primitive.
    String(String),
    /// A numeric primitive.
    Number(Number),
    /// A boolean primitive.
    Boolean(bool),
    /// A null primitive.
    Null,
}

/// One named field value of a UAST node.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue {
    /// A single child node.
    Node(Box<Node>),
    /// An ordered list of child nodes.
    Nodes(Vec<Node>),
    /// A string value.
    String(String),
    /// A numeric value.
    Number(Number),
    /// A boolean value.
    Boolean(bool),
    /// Absent or explicit null.
    Null,
    /// A list of primitive values.
    Primitives(Vec<Primitive>),
}

impl From<&str> for FieldValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for FieldValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<bool> for FieldValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl From<Number> for FieldValue {
    fn from(value: Number) -> Self {
        Self::Number(value)
    }
}

impl From<Primitive> for FieldValue {
    fn from(value: Primitive) -> Self {
        Self::Primitives(vec![value])
    }
}

impl From<Node> for FieldValue {
    fn from(value: Node) -> Self {
        Self::Node(Box::new(value))
    }
}

impl From<Vec<Node>> for FieldValue {
    fn from(value: Vec<Node>) -> Self {
        Self::Nodes(value)
    }
}

/// A UAST node carrying the envelope required by the UAST 0.2 contract.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    kind: Kind,
    fields: Vec<(&'static str, FieldValue)>,
    span: Span,
    language: LanguageId,
    native_kind: Option<String>,
}

impl Node {
    /// Starts a catalogue-validated builder for a node kind.
    pub fn builder(kind: Kind, span: Span, language: LanguageId) -> NodeBuilder {
        let values = Catalogue::fields(kind).iter().map(|_| None).collect();
        NodeBuilder {
            kind,
            span,
            language,
            native_kind: None,
            values,
            error: None,
        }
    }

    /// Returns the node kind.
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// Returns the node source span.
    pub const fn span(&self) -> Span {
        self.span
    }

    /// Returns the file language inherited by every node.
    pub const fn language(&self) -> LanguageId {
        self.language
    }

    /// Returns the optional source parser kind metadata.
    pub fn native_kind(&self) -> Option<&str> {
        self.native_kind.as_deref()
    }

    /// Returns all fields in catalogue declaration order.
    pub fn fields(&self) -> impl Iterator<Item = (&'static str, &FieldValue)> + '_ {
        self.fields.iter().map(|(name, value)| (*name, value))
    }

    /// Returns the raw field value for `name`, if the kind documents it.
    pub fn field(&self, name: &str) -> Option<&FieldValue> {
        self.fields
            .iter()
            .find(|(field, _)| *field == name)
            .map(|(_, value)| value)
    }

    /// Returns the child node stored in `name`.
    pub fn node(&self, name: &str) -> Option<&Self> {
        match self.field(name)? {
            FieldValue::Node(node) => Some(node),
            _ => None,
        }
    }

    /// Returns the child node list stored in `name`.
    pub fn nodes(&self, name: &str) -> Option<&[Self]> {
        match self.field(name)? {
            FieldValue::Nodes(nodes) => Some(nodes),
            _ => None,
        }
    }

    /// Returns the string stored in `name`.
    pub fn string(&self, name: &str) -> Option<&str> {
        match self.field(name)? {
            FieldValue::String(text) => Some(text),
            _ => None,
        }
    }

    /// Returns the number stored in `name`.
    pub fn number(&self, name: &str) -> Option<Number> {
        match self.field(name)? {
            FieldValue::Number(number) => Some(*number),
            _ => None,
        }
    }

    /// Returns the boolean stored in `name`.
    pub fn boolean(&self, name: &str) -> Option<bool> {
        match self.field(name)? {
            FieldValue::Boolean(boolean) => Some(*boolean),
            _ => None,
        }
    }

    /// Returns the primitive list stored in `name`.
    pub fn primitives(&self, name: &str) -> Option<&[Primitive]> {
        match self.field(name)? {
            FieldValue::Primitives(items) => Some(items),
            _ => None,
        }
    }

    /// Returns the strings of a `list<string>` field stored in `name`.
    pub fn string_list(&self, name: &str) -> Option<Vec<&str>> {
        let FieldValue::Primitives(items) = self.field(name)? else {
            return None;
        };
        items
            .iter()
            .map(|item| match item {
                Primitive::String(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Returns whether `name` is explicitly null.
    pub fn is_null(&self, name: &str) -> bool {
        matches!(self.field(name), Some(FieldValue::Null))
    }

    /// Iterates direct child nodes in catalogue field order.
    pub fn children(&self) -> impl Iterator<Item = &Self> + '_ {
        self.fields.iter().flat_map(|(_, value)| match value {
            FieldValue::Node(node) => ChildNodes::One(Some(node.as_ref())),
            FieldValue::Nodes(nodes) => ChildNodes::Many(nodes.iter()),
            _ => ChildNodes::Empty,
        })
    }
}

/// Builder that validates field names and shapes against the UAST catalogue.
pub struct NodeBuilder {
    kind: Kind,
    span: Span,
    language: LanguageId,
    native_kind: Option<String>,
    values: Vec<Option<FieldValue>>,
    error: Option<BuildError>,
}

impl NodeBuilder {
    /// Sets the optional source parser node kind metadata.
    pub fn native_kind(mut self, native_kind: impl Into<String>) -> Self {
        self.native_kind = Some(native_kind.into());
        self
    }

    /// Sets a documented field, recording the first validation error.
    pub fn field(mut self, name: &str, value: impl Into<FieldValue>) -> Self {
        if self.error.is_some() {
            return self;
        }
        let Some((index, info)) = Catalogue::field_with_index(self.kind, name) else {
            self.error = Some(BuildError::UnknownField {
                kind: self.kind,
                field: name.to_owned(),
            });
            return self;
        };
        let value = value.into();
        if self.values[index].is_some() {
            self.error = Some(BuildError::DuplicateField {
                kind: self.kind,
                field: info.name,
            });
            return self;
        }
        if !value_matches(info, &value) {
            self.error = Some(BuildError::WrongShape {
                kind: self.kind,
                field: info.name,
                expected: info.shape,
                nullable: info.nullable,
            });
            return self;
        }
        self.values[index] = Some(value);
        self
    }

    /// Finishes the node, filling omitted nullable fields with `null`.
    pub fn build(self) -> Result<Node, BuildError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let infos = Catalogue::fields(self.kind);
        let mut fields = Vec::with_capacity(infos.len());
        for (info, value) in infos.iter().zip(self.values) {
            match value {
                Some(value) => fields.push((info.name, value)),
                None if info.nullable => fields.push((info.name, FieldValue::Null)),
                None => {
                    return Err(BuildError::MissingField {
                        kind: self.kind,
                        field: info.name,
                    });
                }
            }
        }
        Ok(Node {
            kind: self.kind,
            fields,
            span: self.span,
            language: self.language,
            native_kind: self.native_kind,
        })
    }
}

fn value_matches(info: &FieldInfo, value: &FieldValue) -> bool {
    if matches!(value, FieldValue::Null) {
        return info.nullable;
    }
    match (info.shape, value) {
        (FieldShape::Node, FieldValue::Node(_))
        | (FieldShape::NodeList, FieldValue::Nodes(_))
        | (FieldShape::String, FieldValue::String(_))
        | (FieldShape::Number, FieldValue::Number(_))
        | (FieldShape::Boolean, FieldValue::Boolean(_)) => true,
        (FieldShape::StringList, FieldValue::Primitives(items)) => items
            .iter()
            .all(|item| matches!(item, Primitive::String(_))),
        _ => false,
    }
}

enum ChildNodes<'a> {
    Empty,
    One(Option<&'a Node>),
    Many(std::slice::Iter<'a, Node>),
}

impl<'a> Iterator for ChildNodes<'a> {
    type Item = &'a Node;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Empty => None,
            Self::One(node) => node.take(),
            Self::Many(iter) => iter.next(),
        }
    }
}
