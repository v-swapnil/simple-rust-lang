use crate::ast::*;
use crate::error::{SSError, SSResult, Span};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> SSResult<Program> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            let stmt = self.parse_statement()?;
            statements.push(stmt);
        }

        Ok(Program { statements })
    }

    // ── Statement Parsing ─────────────────────────────────────────────

    fn parse_statement(&mut self) -> SSResult<Stmt> {
        match self.current_kind() {
            TokenKind::Let => self.parse_let(),
            TokenKind::Fn => self.parse_fn_def(),
            TokenKind::Return => self.parse_return(),
            TokenKind::If => self.parse_if(),
            TokenKind::For => self.parse_for(),
            TokenKind::While => self.parse_while(),
            _ => self.parse_expr_stmt(),
        }
    }

    fn parse_let(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        self.expect(TokenKind::Let)?;

        let name = self.expect_identifier()?;

        // Optional type annotation
        let type_ann = if self.check(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(TokenKind::Equal)?;
        let value = self.parse_expression()?;

        Ok(Stmt::Let {
            name,
            type_ann,
            value,
            span,
        })
    }

    fn parse_fn_def(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        self.expect(TokenKind::Fn)?;

        let name = self.expect_identifier()?;

        self.expect(TokenKind::LeftParen)?;
        let params = self.parse_params()?;
        self.expect(TokenKind::RightParen)?;

        // Optional return type
        let return_type = if self.check(&TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(TokenKind::LeftBrace)?;
        let body = self.parse_block()?;
        self.expect(TokenKind::RightBrace)?;

        Ok(Stmt::FnDef {
            name,
            params,
            return_type,
            body,
            span,
        })
    }

    fn parse_params(&mut self) -> SSResult<Vec<Param>> {
        let mut params = Vec::new();

        if self.check(&TokenKind::RightParen) {
            return Ok(params);
        }

        loop {
            let name = self.expect_identifier()?;
            self.expect(TokenKind::Colon)?;
            let type_ann = self.parse_type()?;
            params.push(Param { name, type_ann });

            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance(); // consume comma
        }

        Ok(params)
    }

    fn parse_type(&mut self) -> SSResult<Type> {
        match self.current_kind() {
            TokenKind::TypeInt => {
                self.advance();
                Ok(Type::Int)
            }
            TokenKind::TypeFloat => {
                self.advance();
                Ok(Type::Float)
            }
            TokenKind::TypeString => {
                self.advance();
                Ok(Type::Str)
            }
            TokenKind::TypeBool => {
                self.advance();
                Ok(Type::Bool)
            }
            TokenKind::LeftBracket => {
                self.advance();
                let inner = self.parse_type()?;
                self.expect(TokenKind::RightBracket)?;
                Ok(Type::Array(Box::new(inner)))
            }
            _ => {
                let span = self.current_span();
                Err(SSError::UnexpectedToken {
                    expected: "type".to_string(),
                    found: self.current_lexeme(),
                    span,
                })
            }
        }
    }

    fn parse_return(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        self.expect(TokenKind::Return)?;

        // Check if there's an expression to return
        let value = if !self.check(&TokenKind::RightBrace) && !self.is_at_end() {
            // Check if next token could start an expression
            match self.current_kind() {
                TokenKind::Let | TokenKind::Fn | TokenKind::If
                | TokenKind::For | TokenKind::While | TokenKind::Return => None,
                _ => Some(self.parse_expression()?),
            }
        } else {
            None
        };

        Ok(Stmt::Return { value, span })
    }

    fn parse_if(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        self.expect(TokenKind::If)?;

        let condition = self.parse_expression()?;
        self.expect(TokenKind::LeftBrace)?;
        let then_body = self.parse_block()?;
        self.expect(TokenKind::RightBrace)?;

        let mut else_if_bodies = Vec::new();
        let mut else_body = None;

        while self.check(&TokenKind::Else) {
            self.advance(); // consume 'else'

            if self.check(&TokenKind::If) {
                self.advance(); // consume 'if'
                let cond = self.parse_expression()?;
                self.expect(TokenKind::LeftBrace)?;
                let body = self.parse_block()?;
                self.expect(TokenKind::RightBrace)?;
                else_if_bodies.push((cond, body));
            } else {
                self.expect(TokenKind::LeftBrace)?;
                else_body = Some(self.parse_block()?);
                self.expect(TokenKind::RightBrace)?;
                break;
            }
        }

        Ok(Stmt::If {
            condition,
            then_body,
            else_if_bodies,
            else_body,
            span,
        })
    }

    fn parse_for(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        self.expect(TokenKind::For)?;

        let variable = self.expect_identifier()?;
        self.expect(TokenKind::In)?;
        let iterable = self.parse_expression()?;

        self.expect(TokenKind::LeftBrace)?;
        let body = self.parse_block()?;
        self.expect(TokenKind::RightBrace)?;

        Ok(Stmt::For {
            variable,
            iterable,
            body,
            span,
        })
    }

    fn parse_while(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        self.expect(TokenKind::While)?;

        let condition = self.parse_expression()?;

        self.expect(TokenKind::LeftBrace)?;
        let body = self.parse_block()?;
        self.expect(TokenKind::RightBrace)?;

        Ok(Stmt::While {
            condition,
            body,
            span,
        })
    }

    fn parse_expr_stmt(&mut self) -> SSResult<Stmt> {
        let span = self.current_span();
        let expr = self.parse_expression()?;
        Ok(Stmt::ExprStmt { expr, span })
    }

    fn parse_block(&mut self) -> SSResult<Vec<Stmt>> {
        let mut stmts = Vec::new();
        while !self.check(&TokenKind::RightBrace) && !self.is_at_end() {
            stmts.push(self.parse_statement()?);
        }
        Ok(stmts)
    }

    // ── Expression Parsing (Pratt / precedence climbing) ──────────────

    fn parse_expression(&mut self) -> SSResult<Expr> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> SSResult<Expr> {
        let mut left = self.parse_and()?;

        while self.check(&TokenKind::Or) {
            let span = self.current_span();
            self.advance();
            let right = self.parse_and()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinOp::Or,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_and(&mut self) -> SSResult<Expr> {
        let mut left = self.parse_equality()?;

        while self.check(&TokenKind::And) {
            let span = self.current_span();
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: BinOp::And,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_equality(&mut self) -> SSResult<Expr> {
        let mut left = self.parse_comparison()?;

        while self.check(&TokenKind::EqualEqual) || self.check(&TokenKind::NotEqual) {
            let span = self.current_span();
            let op = if self.check(&TokenKind::EqualEqual) {
                BinOp::Eq
            } else {
                BinOp::NotEq
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> SSResult<Expr> {
        let mut left = self.parse_addition()?;

        while self.check(&TokenKind::Greater)
            || self.check(&TokenKind::Less)
            || self.check(&TokenKind::GreaterEq)
            || self.check(&TokenKind::LessEq)
        {
            let span = self.current_span();
            let op = match self.current_kind() {
                TokenKind::Greater => BinOp::Greater,
                TokenKind::Less => BinOp::Less,
                TokenKind::GreaterEq => BinOp::GreaterEq,
                TokenKind::LessEq => BinOp::LessEq,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_addition()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_addition(&mut self) -> SSResult<Expr> {
        let mut left = self.parse_multiplication()?;

        while self.check(&TokenKind::Plus) || self.check(&TokenKind::Minus) {
            let span = self.current_span();
            let op = if self.check(&TokenKind::Plus) {
                BinOp::Add
            } else {
                BinOp::Sub
            };
            self.advance();
            let right = self.parse_multiplication()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_multiplication(&mut self) -> SSResult<Expr> {
        let mut left = self.parse_unary()?;

        while self.check(&TokenKind::Star)
            || self.check(&TokenKind::Slash)
            || self.check(&TokenKind::Percent)
        {
            let span = self.current_span();
            let op = match self.current_kind() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Mod,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> SSResult<Expr> {
        if self.check(&TokenKind::Minus) {
            let span = self.current_span();
            self.advance();
            let expr = self.parse_unary()?;
            return Ok(Expr::UnaryOp {
                op: UnaryOp::Negate,
                expr: Box::new(expr),
                span,
            });
        }

        if self.check(&TokenKind::Not) {
            let span = self.current_span();
            self.advance();
            let expr = self.parse_unary()?;
            return Ok(Expr::UnaryOp {
                op: UnaryOp::Not,
                expr: Box::new(expr),
                span,
            });
        }

        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> SSResult<Expr> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.check(&TokenKind::LeftBracket) {
                let span = self.current_span();
                self.advance();
                let index = self.parse_expression()?;
                self.expect(TokenKind::RightBracket)?;
                expr = Expr::IndexAccess {
                    object: Box::new(expr),
                    index: Box::new(index),
                    span,
                };
            } else if self.check(&TokenKind::Dot) {
                let span = self.current_span();
                self.advance();
                let field = self.expect_identifier()?;
                expr = Expr::FieldAccess {
                    object: Box::new(expr),
                    field,
                    span,
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> SSResult<Expr> {
        match self.current_kind() {
            TokenKind::IntLiteral(value) => {
                let span = self.current_span();
                let v = value;
                self.advance();
                Ok(Expr::IntLiteral { value: v, span })
            }

            TokenKind::FloatLiteral(value) => {
                let span = self.current_span();
                let v = value;
                self.advance();
                Ok(Expr::FloatLiteral { value: v, span })
            }

            TokenKind::StringLiteral(value) => {
                let span = self.current_span();
                let v = value;
                self.advance();
                // Check for string interpolation
                if v.contains("${") {
                    let parts = self.parse_string_interpolation(&v, &span)?;
                    Ok(Expr::StringInterpolation { parts, span })
                } else {
                    Ok(Expr::StringLiteral { value: v, span })
                }
            }

            TokenKind::BoolLiteral(value) => {
                let span = self.current_span();
                let v = value;
                self.advance();
                Ok(Expr::BoolLiteral { value: v, span })
            }

            // Built-in function calls (print, len, to_string)
            TokenKind::Print | TokenKind::Len | TokenKind::ToString => {
                let span = self.current_span();
                let name = self.current_lexeme();
                self.advance();
                self.expect(TokenKind::LeftParen)?;
                let args = self.parse_args()?;
                self.expect(TokenKind::RightParen)?;
                Ok(Expr::FnCall { name, args, span })
            }

            // Identifier — could be variable or function call
            TokenKind::Identifier(_) => {
                let span = self.current_span();
                let name = self.expect_identifier()?;

                // Check if it's a function call
                if self.check(&TokenKind::LeftParen) {
                    self.advance();
                    let args = self.parse_args()?;
                    self.expect(TokenKind::RightParen)?;
                    Ok(Expr::FnCall { name, args, span })
                } else {
                    Ok(Expr::Identifier { name, span })
                }
            }

            // Parenthesized expression
            TokenKind::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(TokenKind::RightParen)?;
                Ok(expr)
            }

            // Array literal
            TokenKind::LeftBracket => {
                let span = self.current_span();
                self.advance();
                let mut elements = Vec::new();

                if !self.check(&TokenKind::RightBracket) {
                    loop {
                        elements.push(self.parse_expression()?);
                        if !self.check(&TokenKind::Comma) {
                            break;
                        }
                        self.advance();
                    }
                }

                self.expect(TokenKind::RightBracket)?;
                Ok(Expr::ArrayLiteral { elements, span })
            }

            // Object literal
            TokenKind::LeftBrace => {
                let span = self.current_span();
                self.advance();
                let mut fields = Vec::new();

                if !self.check(&TokenKind::RightBrace) {
                    loop {
                        let key = self.expect_identifier()?;
                        self.expect(TokenKind::Colon)?;
                        let value = self.parse_expression()?;
                        fields.push((key, value));

                        if !self.check(&TokenKind::Comma) {
                            break;
                        }
                        self.advance();
                    }
                }

                self.expect(TokenKind::RightBrace)?;
                Ok(Expr::ObjectLiteral { fields, span })
            }

            _ => {
                let span = self.current_span();
                Err(SSError::InvalidExpression { span })
            }
        }
    }

    fn parse_args(&mut self) -> SSResult<Vec<Expr>> {
        let mut args = Vec::new();

        if self.check(&TokenKind::RightParen) {
            return Ok(args);
        }

        loop {
            args.push(self.parse_expression()?);
            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(args)
    }

    fn parse_string_interpolation(&self, s: &str, span: &Span) -> SSResult<Vec<StringPart>> {
        let mut parts = Vec::new();
        let mut current = String::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            if i + 1 < chars.len() && chars[i] == '$' && chars[i + 1] == '{' {
                // Save any literal text before this
                if !current.is_empty() {
                    parts.push(StringPart::Literal(current.clone()));
                    current.clear();
                }

                // Find the closing }
                i += 2; // skip ${
                let mut expr_str = String::new();
                while i < chars.len() && chars[i] != '}' {
                    expr_str.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() {
                    i += 1; // skip }
                }

                // Parse the expression inside ${}
                let mut lexer = crate::lexer::Lexer::new(&expr_str);
                let tokens = lexer.tokenize().map_err(|_| SSError::InvalidExpression {
                    span: span.clone(),
                })?;

                let mut parser = Parser::new(tokens);
                let expr = parser.parse_expression().map_err(|_| SSError::InvalidExpression {
                    span: span.clone(),
                })?;
                parts.push(StringPart::Expression(expr));
            } else {
                current.push(chars[i]);
                i += 1;
            }
        }

        if !current.is_empty() {
            parts.push(StringPart::Literal(current));
        }

        Ok(parts)
    }

    // ── Helper Methods ────────────────────────────────────────────────

    fn current_kind(&self) -> TokenKind {
        if self.pos < self.tokens.len() {
            self.tokens[self.pos].kind.clone()
        } else {
            TokenKind::EOF
        }
    }

    fn current_span(&self) -> Span {
        if self.pos < self.tokens.len() {
            self.tokens[self.pos].span.clone()
        } else {
            Span::new(0, 0, 0)
        }
    }

    fn current_lexeme(&self) -> String {
        if self.pos < self.tokens.len() {
            self.tokens[self.pos].lexeme.clone()
        } else {
            String::new()
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current_kind()) == std::mem::discriminant(kind)
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn expect(&mut self, kind: TokenKind) -> SSResult<()> {
        if self.check(&kind) {
            self.advance();
            Ok(())
        } else if self.is_at_end() {
            Err(SSError::UnexpectedEOF {
                expected: format!("{:?}", kind),
            })
        } else {
            Err(SSError::UnexpectedToken {
                expected: format!("{:?}", kind),
                found: self.current_lexeme(),
                span: self.current_span(),
            })
        }
    }

    fn expect_identifier(&mut self) -> SSResult<String> {
        if let TokenKind::Identifier(name) = self.current_kind() {
            self.advance();
            Ok(name)
        } else if self.is_at_end() {
            Err(SSError::UnexpectedEOF {
                expected: "identifier".to_string(),
            })
        } else {
            Err(SSError::UnexpectedToken {
                expected: "identifier".to_string(),
                found: self.current_lexeme(),
                span: self.current_span(),
            })
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len() || self.current_kind() == TokenKind::EOF
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse_str(input: &str) -> SSResult<Program> {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_parse_let() {
        let program = parse_str("let x = 42").unwrap();
        assert_eq!(program.statements.len(), 1);
        match &program.statements[0] {
            Stmt::Let { name, .. } => assert_eq!(name, "x"),
            _ => panic!("Expected Let statement"),
        }
    }

    #[test]
    fn test_parse_function() {
        let program = parse_str("fn add(a: int, b: int) -> int { return a + b }").unwrap();
        assert_eq!(program.statements.len(), 1);
        match &program.statements[0] {
            Stmt::FnDef { name, params, .. } => {
                assert_eq!(name, "add");
                assert_eq!(params.len(), 2);
            }
            _ => panic!("Expected FnDef statement"),
        }
    }

    #[test]
    fn test_parse_if_else() {
        let program = parse_str("if x > 10 { print(x) } else { print(0) }").unwrap();
        assert_eq!(program.statements.len(), 1);
        match &program.statements[0] {
            Stmt::If { else_body, .. } => {
                assert!(else_body.is_some());
            }
            _ => panic!("Expected If statement"),
        }
    }

    #[test]
    fn test_parse_array() {
        let program = parse_str("let nums = [1, 2, 3]").unwrap();
        match &program.statements[0] {
            Stmt::Let { value, .. } => match value {
                Expr::ArrayLiteral { elements, .. } => {
                    assert_eq!(elements.len(), 3);
                }
                _ => panic!("Expected ArrayLiteral"),
            },
            _ => panic!("Expected Let"),
        }
    }

    #[test]
    fn test_parse_object() {
        let program = parse_str("let obj = { name: \"Alice\", age: 30 }").unwrap();
        match &program.statements[0] {
            Stmt::Let { value, .. } => match value {
                Expr::ObjectLiteral { fields, .. } => {
                    assert_eq!(fields.len(), 2);
                    assert_eq!(fields[0].0, "name");
                    assert_eq!(fields[1].0, "age");
                }
                _ => panic!("Expected ObjectLiteral"),
            },
            _ => panic!("Expected Let"),
        }
    }
}
