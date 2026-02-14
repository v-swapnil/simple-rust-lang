use std::fmt;

/// Represents a position in the source code
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

impl Span {
    pub fn new(line: usize, column: usize, length: usize) -> Self {
        Self { line, column, length }
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
}

/// All error types in the SimpleScript compiler
#[derive(Debug, Clone)]
pub enum SSError {
    // Lexer errors
    UnexpectedCharacter { ch: char, span: Span },
    UnterminatedString { span: Span },
    InvalidNumber { value: String, span: Span },

    // Parser errors
    UnexpectedToken { expected: String, found: String, span: Span },
    UnexpectedEOF { expected: String },
    InvalidExpression { span: Span },

    // Semantic errors
    UndefinedVariable { name: String, span: Span },
    UndefinedFunction { name: String, span: Span },
    FunctionUsedBeforeDefinition { name: String, span: Span },
    TypeMismatch { expected: String, found: String, span: Span },
    ArgumentCountMismatch { function: String, expected: usize, found: usize, span: Span },
    DuplicateDefinition { name: String, span: Span },

    // General
    FileNotFound { path: String },
    CompilationFailed { message: String },
}

impl fmt::Display for SSError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SSError::UnexpectedCharacter { ch, span } => {
                write!(f, "Error at {}: unexpected character '{}'", span, ch)
            }
            SSError::UnterminatedString { span } => {
                write!(f, "Error at {}: unterminated string literal", span)
            }
            SSError::InvalidNumber { value, span } => {
                write!(f, "Error at {}: invalid number '{}'", span, value)
            }
            SSError::UnexpectedToken { expected, found, span } => {
                write!(f, "Error at {}: expected {}, found '{}'", span, expected, found)
            }
            SSError::UnexpectedEOF { expected } => {
                write!(f, "Error: unexpected end of file, expected {}", expected)
            }
            SSError::InvalidExpression { span } => {
                write!(f, "Error at {}: invalid expression", span)
            }
            SSError::UndefinedVariable { name, span } => {
                write!(f, "Error at {}: undefined variable '{}'", span, name)
            }
            SSError::UndefinedFunction { name, span } => {
                write!(f, "Error at {}: undefined function '{}'", span, name)
            }
            SSError::FunctionUsedBeforeDefinition { name, span } => {
                write!(f, "Error at {}: function '{}' used before its definition (no hoisting)", span, name)
            }
            SSError::TypeMismatch { expected, found, span } => {
                write!(f, "Error at {}: type mismatch — expected {}, found {}", span, expected, found)
            }
            SSError::ArgumentCountMismatch { function, expected, found, span } => {
                write!(f, "Error at {}: function '{}' expects {} arguments, got {}", span, function, expected, found)
            }
            SSError::DuplicateDefinition { name, span } => {
                write!(f, "Error at {}: '{}' is already defined", span, name)
            }
            SSError::FileNotFound { path } => {
                write!(f, "Error: file not found: {}", path)
            }
            SSError::CompilationFailed { message } => {
                write!(f, "Compilation failed: {}", message)
            }
        }
    }
}

impl std::error::Error for SSError {}

pub type SSResult<T> = Result<T, SSError>;
