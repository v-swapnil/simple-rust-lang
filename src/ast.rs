use crate::error::Span;

/// All possible token types in SimpleScript
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    BoolLiteral(bool),

    // Identifier
    Identifier(String),

    // Keywords
    Let,
    Fn,
    Return,
    If,
    Else,
    For,
    In,
    While,
    And,
    Or,
    Not,

    // Types
    TypeInt,
    TypeFloat,
    TypeString,
    TypeBool,

    // Built-in functions
    Print,
    Len,
    ToString,

    // Operators
    Plus,        // +
    Minus,       // -
    Star,        // *
    Slash,       // /
    Percent,     // %
    Equal,       // =
    EqualEqual,  // ==
    NotEqual,    // !=
    Greater,     // >
    Less,        // <
    GreaterEq,   // >=
    LessEq,      // <=
    Arrow,       // ->

    // Delimiters
    LeftParen,   // (
    RightParen,  // )
    LeftBrace,   // {
    RightBrace,  // }
    LeftBracket, // [
    RightBracket,// ]
    Comma,       // ,
    Colon,       // :
    Dot,         // .

    // Special
    EOF,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub lexeme: String,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, lexeme: String) -> Self {
        Self { kind, span, lexeme }
    }
}

/// AST Node types for SimpleScript
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    Str,
    Bool,
    Array(Box<Type>),
    Object,
    Void,
    Inferred, // type to be inferred
}

/// Expressions — produce a value
#[derive(Debug, Clone)]
pub enum Expr {
    // Literals
    IntLiteral { value: i64, span: Span },
    FloatLiteral { value: f64, span: Span },
    StringLiteral { value: String, span: Span },
    BoolLiteral { value: bool, span: Span },

    // Variable reference
    Identifier { name: String, span: Span },

    // Binary operation: left op right
    BinaryOp {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
        span: Span,
    },

    // Unary operation: op expr
    UnaryOp {
        op: UnaryOp,
        expr: Box<Expr>,
        span: Span,
    },

    // Function call
    FnCall {
        name: String,
        args: Vec<Expr>,
        span: Span,
    },

    // Array literal
    ArrayLiteral {
        elements: Vec<Expr>,
        span: Span,
    },

    // Object literal
    ObjectLiteral {
        fields: Vec<(String, Expr)>,
        span: Span,
    },

    // Index access: arr[0]
    IndexAccess {
        object: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },

    // Field access: obj.field
    FieldAccess {
        object: Box<Expr>,
        field: String,
        span: Span,
    },

    // String interpolation (pre-processed into parts)
    StringInterpolation {
        parts: Vec<StringPart>,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub enum StringPart {
    Literal(String),
    Expression(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Greater,
    Less,
    GreaterEq,
    LessEq,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Negate,
    Not,
}

/// Statements — perform an action
#[derive(Debug, Clone)]
pub enum Stmt {
    // Variable declaration: let x = expr
    Let {
        name: String,
        type_ann: Option<Type>,
        value: Expr,
        span: Span,
    },

    // Function definition
    FnDef {
        name: String,
        params: Vec<Param>,
        return_type: Option<Type>,
        body: Vec<Stmt>,
        span: Span,
    },

    // Return statement
    Return {
        value: Option<Expr>,
        span: Span,
    },

    // Expression statement (function call as statement, etc.)
    ExprStmt {
        expr: Expr,
        span: Span,
    },

    // If/else
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_if_bodies: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
        span: Span,
    },

    // For loop
    For {
        variable: String,
        iterable: Expr,
        body: Vec<Stmt>,
        span: Span,
    },

    // While loop
    While {
        condition: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub type_ann: Type,
}

/// A complete SimpleScript program
#[derive(Debug, Clone)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
