use crate::ast::*;

/// Generates Rust source code from a SimpleScript AST.
pub struct CodeGen {
    output: String,
    indent: usize,
    /// Tracks whether we need HashMap import
    needs_hashmap: bool,
}

impl CodeGen {
    pub fn new() -> Self {
        Self {
            output: String::new(),
            indent: 0,
            needs_hashmap: false,
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        // First pass: scan for object literals to know if we need HashMap
        self.scan_for_objects(&program.statements);

        // Separate top-level functions from main body statements
        let mut functions: Vec<&Stmt> = Vec::new();
        let mut main_body: Vec<&Stmt> = Vec::new();

        for stmt in &program.statements {
            match stmt {
                Stmt::FnDef { .. } => functions.push(stmt),
                _ => main_body.push(stmt),
            }
        }

        // Generate imports
        if self.needs_hashmap {
            self.emit_line("use std::collections::HashMap;");
            self.emit_line("");
        }

        // Generate top-level functions
        for func in &functions {
            self.gen_stmt(func);
            self.emit_line("");
        }

        // Generate main function
        self.emit_line("fn main() {");
        self.indent += 1;
        for stmt in &main_body {
            self.gen_stmt(stmt);
        }
        self.indent -= 1;
        self.emit_line("}");

        self.output.clone()
    }

    fn gen_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, value, .. } => {
                let value_str = self.gen_expr(value);
                self.emit_line(&format!("let {} = {};", name, value_str));
            }

            Stmt::FnDef { name, params, return_type, body, .. } => {
                let params_str = params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, self.type_to_rust(&p.type_ann)))
                    .collect::<Vec<_>>()
                    .join(", ");

                let ret_str = match return_type {
                    Some(t) => format!(" -> {}", self.type_to_rust(t)),
                    None => String::new(),
                };

                self.emit_line(&format!("fn {}({}){} {{", name, params_str, ret_str));
                self.indent += 1;
                for s in body {
                    self.gen_stmt(s);
                }
                self.indent -= 1;
                self.emit_line("}");
            }

            Stmt::Return { value, .. } => {
                match value {
                    Some(expr) => {
                        let val = self.gen_expr(expr);
                        self.emit_line(&format!("return {};", val));
                    }
                    None => {
                        self.emit_line("return;");
                    }
                }
            }

            Stmt::ExprStmt { expr, .. } => {
                let expr_str = self.gen_expr(expr);
                // Function calls that are statements end with ;
                self.emit_line(&format!("{};", expr_str));
            }

            Stmt::If { condition, then_body, else_if_bodies, else_body, .. } => {
                let cond = self.gen_expr(condition);
                self.emit_line(&format!("if {} {{", cond));
                self.indent += 1;
                for s in then_body {
                    self.gen_stmt(s);
                }
                self.indent -= 1;

                for (cond, body) in else_if_bodies {
                    let c = self.gen_expr(cond);
                    self.emit_line(&format!("}} else if {} {{", c));
                    self.indent += 1;
                    for s in body {
                        self.gen_stmt(s);
                    }
                    self.indent -= 1;
                }

                if let Some(body) = else_body {
                    self.emit_line("} else {");
                    self.indent += 1;
                    for s in body {
                        self.gen_stmt(s);
                    }
                    self.indent -= 1;
                }

                self.emit_line("}");
            }

            Stmt::For { variable, iterable, body, .. } => {
                let iter = self.gen_expr(iterable);
                // Clone the iterable so the loop variable is owned, not a reference
                self.emit_line(&format!("for {} in {}.clone() {{", variable, iter));
                self.indent += 1;
                for s in body {
                    self.gen_stmt(s);
                }
                self.indent -= 1;
                self.emit_line("}");
            }

            Stmt::While { condition, body, .. } => {
                let cond = self.gen_expr(condition);
                self.emit_line(&format!("while {} {{", cond));
                self.indent += 1;
                for s in body {
                    self.gen_stmt(s);
                }
                self.indent -= 1;
                self.emit_line("}");
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> String {
        match expr {
            Expr::IntLiteral { value, .. } => format!("{}", value),

            Expr::FloatLiteral { value, .. } => {
                let s = format!("{}", value);
                // Ensure it has a decimal point for Rust
                if s.contains('.') { s } else { format!("{}.0", s) }
            }

            Expr::StringLiteral { value, .. } => {
                format!("String::from(\"{}\")", self.escape_rust_string(value))
            }

            Expr::BoolLiteral { value, .. } => format!("{}", value),

            Expr::Identifier { name, .. } => name.clone(),

            Expr::BinaryOp { left, op, right, .. } => {
                let l = self.gen_expr(left);
                let r = self.gen_expr(right);
                let op_str = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Mod => "%",
                    BinOp::Eq => "==",
                    BinOp::NotEq => "!=",
                    BinOp::Greater => ">",
                    BinOp::Less => "<",
                    BinOp::GreaterEq => ">=",
                    BinOp::LessEq => "<=",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                };
                format!("{} {} {}", l, op_str, r)
            }

            Expr::UnaryOp { op, expr: inner, .. } => {
                let e = self.gen_expr(inner);
                match op {
                    UnaryOp::Negate => format!("(-{})", e),
                    UnaryOp::Not => format!("(!{})", e),
                }
            }

            Expr::FnCall { name, args, .. } => {
                let args_str = args.iter().map(|a| self.gen_expr(a)).collect::<Vec<_>>().join(", ");

                match name.as_str() {
                    "print" => {
                        if args.len() == 1 {
                            match &args[0] {
                                Expr::StringInterpolation { parts, .. } => {
                                    self.gen_println_interpolated(parts)
                                }
                                Expr::StringLiteral { value, .. } => {
                                    if value.contains("${") {
                                        // Shouldn't reach here since parser converts these,
                                        // but handle just in case
                                        format!("println!(\"{}\")", self.escape_rust_string(value))
                                    } else {
                                        format!("println!(\"{}\")", self.escape_rust_string(value))
                                    }
                                }
                                _ => {
                                    format!("println!(\"{{}}\", {})", args_str)
                                }
                            }
                        } else {
                            format!("println!(\"{{}}\", {})", args_str)
                        }
                    }
                    "len" => {
                        format!("{}.len()", args_str)
                    }
                    "to_string" => {
                        format!("{}.to_string()", args_str)
                    }
                    _ => {
                        format!("{}({})", name, args_str)
                    }
                }
            }

            Expr::ArrayLiteral { elements, .. } => {
                let elems = elements.iter().map(|e| self.gen_expr(e)).collect::<Vec<_>>().join(", ");
                format!("vec![{}]", elems)
            }

            Expr::ObjectLiteral { fields, .. } => {
                let mut lines = Vec::new();
                lines.push("{\n".to_string());
                let inner_indent = "    ".repeat(self.indent + 1);
                let map_indent = "    ".repeat(self.indent);

                lines.push(format!("{}let mut _map = HashMap::new();\n", inner_indent));
                for (key, value) in fields {
                    let v = self.gen_expr(value);
                    lines.push(format!(
                        "{}_map.insert(String::from(\"{}\"), {});\n",
                        inner_indent, key, v
                    ));
                }
                lines.push(format!("{}_map\n", inner_indent));
                lines.push(format!("{}}}", map_indent));
                lines.join("")
            }

            Expr::IndexAccess { object, index, .. } => {
                let obj = self.gen_expr(object);
                let idx = self.gen_expr(index);
                format!("{}[{} as usize]", obj, idx)
            }

            Expr::FieldAccess { object, field, .. } => {
                let obj = self.gen_expr(object);
                // For objects (HashMaps), use .get()
                format!("{}[&String::from(\"{}\")]", obj, field)
            }

            Expr::StringInterpolation { parts, .. } => {
                let mut format_str = String::new();
                let mut format_args = Vec::new();

                for part in parts {
                    match part {
                        StringPart::Literal(s) => {
                            format_str.push_str(&self.escape_rust_string(s));
                        }
                        StringPart::Expression(expr) => {
                            format_str.push_str("{}");
                            format_args.push(self.gen_expr(expr));
                        }
                    }
                }

                if format_args.is_empty() {
                    format!("String::from(\"{}\")", format_str)
                } else {
                    format!("format!(\"{}\"{})", format_str,
                        format_args.iter().map(|a| format!(", {}", a)).collect::<String>())
                }
            }
        }
    }

    fn gen_println_interpolated(&self, parts: &[StringPart]) -> String {
        let mut format_str = String::new();
        let mut format_args = Vec::new();

        for part in parts {
            match part {
                StringPart::Literal(s) => {
                    format_str.push_str(&self.escape_rust_string(s));
                }
                StringPart::Expression(expr) => {
                    format_str.push_str("{}");
                    format_args.push(self.gen_expr(expr));
                }
            }
        }

        if format_args.is_empty() {
            format!("println!(\"{}\")", format_str)
        } else {
            format!("println!(\"{}\"{})", format_str,
                format_args.iter().map(|a| format!(", {}", a)).collect::<String>())
        }
    }

    fn type_to_rust(&self, t: &Type) -> String {
        match t {
            Type::Int => "i64".to_string(),
            Type::Float => "f64".to_string(),
            Type::Str => "String".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Array(inner) => format!("Vec<{}>", self.type_to_rust(inner)),
            Type::Object => "HashMap<String, String>".to_string(), // simplified for v1
            Type::Void => "()".to_string(),
            Type::Inferred => "auto".to_string(), // should not appear in generated code
        }
    }

    fn escape_rust_string(&self, s: &str) -> String {
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\t', "\\t")
    }

    fn emit_line(&mut self, line: &str) {
        let indent = "    ".repeat(self.indent);
        self.output.push_str(&format!("{}{}\n", indent, line));
    }

    /// Scan AST to determine if HashMap import is needed
    fn scan_for_objects(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            match stmt {
                Stmt::Let { value, .. } => self.scan_expr_for_objects(value),
                Stmt::FnDef { body, .. } => self.scan_for_objects(body),
                Stmt::ExprStmt { expr, .. } => self.scan_expr_for_objects(expr),
                Stmt::Return { value, .. } => {
                    if let Some(v) = value {
                        self.scan_expr_for_objects(v);
                    }
                }
                Stmt::If { condition, then_body, else_if_bodies, else_body, .. } => {
                    self.scan_expr_for_objects(condition);
                    self.scan_for_objects(then_body);
                    for (c, b) in else_if_bodies {
                        self.scan_expr_for_objects(c);
                        self.scan_for_objects(b);
                    }
                    if let Some(b) = else_body {
                        self.scan_for_objects(b);
                    }
                }
                Stmt::For { iterable, body, .. } => {
                    self.scan_expr_for_objects(iterable);
                    self.scan_for_objects(body);
                }
                Stmt::While { condition, body, .. } => {
                    self.scan_expr_for_objects(condition);
                    self.scan_for_objects(body);
                }
            }
        }
    }

    fn scan_expr_for_objects(&mut self, expr: &Expr) {
        match expr {
            Expr::ObjectLiteral { .. } => {
                self.needs_hashmap = true;
            }
            Expr::BinaryOp { left, right, .. } => {
                self.scan_expr_for_objects(left);
                self.scan_expr_for_objects(right);
            }
            Expr::UnaryOp { expr: inner, .. } => {
                self.scan_expr_for_objects(inner);
            }
            Expr::FnCall { args, .. } => {
                for a in args {
                    self.scan_expr_for_objects(a);
                }
            }
            Expr::ArrayLiteral { elements, .. } => {
                for e in elements {
                    self.scan_expr_for_objects(e);
                }
            }
            Expr::IndexAccess { object, index, .. } => {
                self.scan_expr_for_objects(object);
                self.scan_expr_for_objects(index);
            }
            Expr::FieldAccess { object, .. } => {
                self.scan_expr_for_objects(object);
            }
            Expr::StringInterpolation { parts, .. } => {
                for part in parts {
                    if let StringPart::Expression(e) = part {
                        self.scan_expr_for_objects(e);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn compile_str(input: &str) -> String {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();
        let mut codegen = CodeGen::new();
        codegen.generate(&program)
    }

    #[test]
    fn test_simple_let() {
        let output = compile_str("let x = 42");
        assert!(output.contains("let x = 42;"));
        assert!(output.contains("fn main()"));
    }

    #[test]
    fn test_function() {
        let output = compile_str("fn add(a: int, b: int) -> int { return a + b }");
        assert!(output.contains("fn add(a: i64, b: i64) -> i64"));
        assert!(output.contains("return a + b;"));
    }

    #[test]
    fn test_print() {
        let output = compile_str("print(42)");
        assert!(output.contains("println!(\"{}\", 42)"));
    }

    #[test]
    fn test_array() {
        let output = compile_str("let nums = [1, 2, 3]");
        assert!(output.contains("vec![1, 2, 3]"));
    }

    #[test]
    fn test_for_loop() {
        let output = compile_str("let nums = [1, 2, 3]\nfor n in nums { print(n) }");
        assert!(output.contains("for n in nums.clone()"));
    }
}
