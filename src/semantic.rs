use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::error::{SSError, SSResult, Span};

/// Semantic analyzer enforces:
/// 1. Variables defined before use
/// 2. Functions defined before call (no hoisting)
/// 3. No duplicate definitions in same scope
/// 4. Correct argument counts for function calls
pub struct SemanticAnalyzer {
    /// Stack of scopes. Each scope maps name → definition kind.
    scopes: Vec<HashMap<String, SymbolKind>>,
    /// Track function signatures for arity checking
    functions: HashMap<String, FnSignature>,
    /// Set of built-in functions
    builtins: HashSet<String>,
    /// Errors collected during analysis
    errors: Vec<SSError>,
}

#[derive(Debug, Clone)]
enum SymbolKind {
    Variable,
    Function,
}

#[derive(Debug, Clone)]
struct FnSignature {
    param_count: usize,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let mut builtins = HashSet::new();
        builtins.insert("print".to_string());
        builtins.insert("len".to_string());
        builtins.insert("to_string".to_string());

        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
            builtins,
            errors: Vec::new(),
        }
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), Vec<SSError>> {
        for stmt in &program.statements {
            self.analyze_stmt(stmt);
        }

        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.clone())
        }
    }

    fn analyze_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, value, span, .. } => {
                // Analyze the value expression first (before defining the variable)
                self.analyze_expr(value);

                // Check for duplicate in current scope
                if self.current_scope().contains_key(name) {
                    self.errors.push(SSError::DuplicateDefinition {
                        name: name.clone(),
                        span: span.clone(),
                    });
                } else {
                    self.define(name, SymbolKind::Variable);
                }
            }

            Stmt::FnDef { name, params, body, span, .. } => {
                // Check for duplicate in current scope
                if self.current_scope().contains_key(name) {
                    self.errors.push(SSError::DuplicateDefinition {
                        name: name.clone(),
                        span: span.clone(),
                    });
                    return;
                }

                // Define the function (available after this point)
                self.define(name, SymbolKind::Function);
                self.functions.insert(
                    name.clone(),
                    FnSignature {
                        param_count: params.len(),
                    },
                );

                // Analyze body in a new scope with params defined
                self.push_scope();
                for param in params {
                    self.define(&param.name, SymbolKind::Variable);
                }
                // Also allow recursion — the function itself is available inside its body
                self.define(name, SymbolKind::Function);

                for s in body {
                    self.analyze_stmt(s);
                }
                self.pop_scope();
            }

            Stmt::Return { value, .. } => {
                if let Some(expr) = value {
                    self.analyze_expr(expr);
                }
            }

            Stmt::ExprStmt { expr, .. } => {
                self.analyze_expr(expr);
            }

            Stmt::If { condition, then_body, else_if_bodies, else_body, .. } => {
                self.analyze_expr(condition);

                self.push_scope();
                for s in then_body {
                    self.analyze_stmt(s);
                }
                self.pop_scope();

                for (cond, body) in else_if_bodies {
                    self.analyze_expr(cond);
                    self.push_scope();
                    for s in body {
                        self.analyze_stmt(s);
                    }
                    self.pop_scope();
                }

                if let Some(body) = else_body {
                    self.push_scope();
                    for s in body {
                        self.analyze_stmt(s);
                    }
                    self.pop_scope();
                }
            }

            Stmt::For { variable, iterable, body, .. } => {
                self.analyze_expr(iterable);

                self.push_scope();
                self.define(variable, SymbolKind::Variable);
                for s in body {
                    self.analyze_stmt(s);
                }
                self.pop_scope();
            }

            Stmt::While { condition, body, .. } => {
                self.analyze_expr(condition);

                self.push_scope();
                for s in body {
                    self.analyze_stmt(s);
                }
                self.pop_scope();
            }
        }
    }

    fn analyze_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Identifier { name, span } => {
                if !self.is_defined(name) {
                    self.errors.push(SSError::UndefinedVariable {
                        name: name.clone(),
                        span: span.clone(),
                    });
                }
            }

            Expr::BinaryOp { left, right, .. } => {
                self.analyze_expr(left);
                self.analyze_expr(right);
            }

            Expr::UnaryOp { expr: inner, .. } => {
                self.analyze_expr(inner);
            }

            Expr::FnCall { name, args, span } => {
                // Check builtins
                if !self.builtins.contains(name) {
                    if !self.is_defined(name) {
                        self.errors.push(SSError::UndefinedFunction {
                            name: name.clone(),
                            span: span.clone(),
                        });
                    } else {
                        // Check arity
                        if let Some(sig) = self.functions.get(name) {
                            if sig.param_count != args.len() {
                                self.errors.push(SSError::ArgumentCountMismatch {
                                    function: name.clone(),
                                    expected: sig.param_count,
                                    found: args.len(),
                                    span: span.clone(),
                                });
                            }
                        }
                    }
                }

                for arg in args {
                    self.analyze_expr(arg);
                }
            }

            Expr::ArrayLiteral { elements, .. } => {
                for elem in elements {
                    self.analyze_expr(elem);
                }
            }

            Expr::ObjectLiteral { fields, .. } => {
                for (_, value) in fields {
                    self.analyze_expr(value);
                }
            }

            Expr::IndexAccess { object, index, .. } => {
                self.analyze_expr(object);
                self.analyze_expr(index);
            }

            Expr::FieldAccess { object, .. } => {
                self.analyze_expr(object);
            }

            Expr::StringInterpolation { parts, .. } => {
                for part in parts {
                    if let StringPart::Expression(expr) = part {
                        self.analyze_expr(expr);
                    }
                }
            }

            // Literals need no analysis
            Expr::IntLiteral { .. }
            | Expr::FloatLiteral { .. }
            | Expr::StringLiteral { .. }
            | Expr::BoolLiteral { .. } => {}
        }
    }

    // ── Scope Management ──────────────────────────────────────────────

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn current_scope(&mut self) -> &mut HashMap<String, SymbolKind> {
        self.scopes.last_mut().unwrap()
    }

    fn define(&mut self, name: &str, kind: SymbolKind) {
        self.current_scope().insert(name.to_string(), kind);
    }

    fn is_defined(&self, name: &str) -> bool {
        // Walk scopes from innermost to outermost
        for scope in self.scopes.iter().rev() {
            if scope.contains_key(name) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn analyze_str(input: &str) -> Result<(), Vec<SSError>> {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();
        let mut analyzer = SemanticAnalyzer::new();
        analyzer.analyze(&program)
    }

    #[test]
    fn test_undefined_variable() {
        let result = analyze_str("print(x)");
        assert!(result.is_err());
    }

    #[test]
    fn test_defined_variable() {
        let result = analyze_str("let x = 42\nprint(x)");
        assert!(result.is_ok());
    }

    #[test]
    fn test_function_before_call() {
        let result = analyze_str("fn add(a: int, b: int) -> int { return a + b }\nlet x = add(1, 2)");
        assert!(result.is_ok());
    }

    #[test]
    fn test_function_after_call() {
        let result = analyze_str("let x = foo(1, 2)\nfn foo(a: int, b: int) -> int { return a + b }");
        assert!(result.is_err());
    }

    #[test]
    fn test_wrong_arg_count() {
        let result = analyze_str("fn add(a: int, b: int) -> int { return a + b }\nlet x = add(1)");
        assert!(result.is_err());
    }

    #[test]
    fn test_duplicate_definition() {
        let result = analyze_str("let x = 1\nlet x = 2");
        assert!(result.is_err());
    }
}
