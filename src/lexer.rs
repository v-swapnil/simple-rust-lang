use crate::ast::{Token, TokenKind};
use crate::error::{SSError, SSResult, Span};

pub struct Lexer {
    source: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            pos: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn tokenize(&mut self) -> SSResult<Vec<Token>> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace_and_comments();

            if self.is_at_end() {
                tokens.push(Token::new(
                    TokenKind::EOF,
                    Span::new(self.line, self.column, 0),
                    String::new(),
                ));
                break;
            }

            let token = self.next_token()?;
            tokens.push(token);
        }

        Ok(tokens)
    }

    fn next_token(&mut self) -> SSResult<Token> {
        let ch = self.current();
        let start_line = self.line;
        let start_col = self.column;

        match ch {
            // Single-character tokens
            '+' => self.single_char_token(TokenKind::Plus, start_line, start_col),
            '*' => self.single_char_token(TokenKind::Star, start_line, start_col),
            '%' => self.single_char_token(TokenKind::Percent, start_line, start_col),
            '(' => self.single_char_token(TokenKind::LeftParen, start_line, start_col),
            ')' => self.single_char_token(TokenKind::RightParen, start_line, start_col),
            '{' => self.single_char_token(TokenKind::LeftBrace, start_line, start_col),
            '}' => self.single_char_token(TokenKind::RightBrace, start_line, start_col),
            '[' => self.single_char_token(TokenKind::LeftBracket, start_line, start_col),
            ']' => self.single_char_token(TokenKind::RightBracket, start_line, start_col),
            ',' => self.single_char_token(TokenKind::Comma, start_line, start_col),
            ':' => self.single_char_token(TokenKind::Colon, start_line, start_col),
            '.' => self.single_char_token(TokenKind::Dot, start_line, start_col),

            // Two-character tokens or single
            '-' => {
                self.advance();
                if self.match_char('>') {
                    Ok(Token::new(
                        TokenKind::Arrow,
                        Span::new(start_line, start_col, 2),
                        "->".to_string(),
                    ))
                } else {
                    Ok(Token::new(
                        TokenKind::Minus,
                        Span::new(start_line, start_col, 1),
                        "-".to_string(),
                    ))
                }
            }

            '/' => {
                self.advance();
                Ok(Token::new(
                    TokenKind::Slash,
                    Span::new(start_line, start_col, 1),
                    "/".to_string(),
                ))
            }

            '=' => {
                self.advance();
                if self.match_char('=') {
                    Ok(Token::new(
                        TokenKind::EqualEqual,
                        Span::new(start_line, start_col, 2),
                        "==".to_string(),
                    ))
                } else {
                    Ok(Token::new(
                        TokenKind::Equal,
                        Span::new(start_line, start_col, 1),
                        "=".to_string(),
                    ))
                }
            }

            '!' => {
                self.advance();
                if self.match_char('=') {
                    Ok(Token::new(
                        TokenKind::NotEqual,
                        Span::new(start_line, start_col, 2),
                        "!=".to_string(),
                    ))
                } else {
                    Err(SSError::UnexpectedCharacter {
                        ch: '!',
                        span: Span::new(start_line, start_col, 1),
                    })
                }
            }

            '>' => {
                self.advance();
                if self.match_char('=') {
                    Ok(Token::new(
                        TokenKind::GreaterEq,
                        Span::new(start_line, start_col, 2),
                        ">=".to_string(),
                    ))
                } else {
                    Ok(Token::new(
                        TokenKind::Greater,
                        Span::new(start_line, start_col, 1),
                        ">".to_string(),
                    ))
                }
            }

            '<' => {
                self.advance();
                if self.match_char('=') {
                    Ok(Token::new(
                        TokenKind::LessEq,
                        Span::new(start_line, start_col, 2),
                        "<=".to_string(),
                    ))
                } else {
                    Ok(Token::new(
                        TokenKind::Less,
                        Span::new(start_line, start_col, 1),
                        "<".to_string(),
                    ))
                }
            }

            // String literals
            '"' => self.read_string(),

            // Numbers
            c if c.is_ascii_digit() => self.read_number(),

            // Identifiers and keywords
            c if c.is_alphabetic() || c == '_' => self.read_identifier(),

            _ => {
                let span = Span::new(start_line, start_col, 1);
                self.advance();
                Err(SSError::UnexpectedCharacter { ch, span })
            }
        }
    }

    fn single_char_token(&mut self, kind: TokenKind, line: usize, col: usize) -> SSResult<Token> {
        let ch = self.current();
        self.advance();
        Ok(Token::new(kind, Span::new(line, col, 1), ch.to_string()))
    }

    fn read_string(&mut self) -> SSResult<Token> {
        let start_line = self.line;
        let start_col = self.column;
        self.advance(); // skip opening "

        let mut value = String::new();
        while !self.is_at_end() && self.current() != '"' {
            if self.current() == '\\' {
                self.advance();
                if self.is_at_end() {
                    return Err(SSError::UnterminatedString {
                        span: Span::new(start_line, start_col, 1),
                    });
                }
                match self.current() {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    '\\' => value.push('\\'),
                    '"' => value.push('"'),
                    '$' => value.push('$'),
                    _ => {
                        value.push('\\');
                        value.push(self.current());
                    }
                }
            } else {
                value.push(self.current());
            }
            self.advance();
        }

        if self.is_at_end() {
            return Err(SSError::UnterminatedString {
                span: Span::new(start_line, start_col, 1),
            });
        }

        self.advance(); // skip closing "
        let len = value.len() + 2; // include quotes
        Ok(Token::new(
            TokenKind::StringLiteral(value.clone()),
            Span::new(start_line, start_col, len),
            format!("\"{}\"", value),
        ))
    }

    fn read_number(&mut self) -> SSResult<Token> {
        let start_line = self.line;
        let start_col = self.column;
        let start_pos = self.pos;

        let mut num_str = String::new();
        let mut is_float = false;

        while !self.is_at_end() && (self.current().is_ascii_digit() || self.current() == '.') {
            if self.current() == '.' {
                // Check if the next char is a digit (decimal point) or something else (field access)
                if is_float {
                    break; // second dot, stop
                }
                // Peek ahead
                if self.pos + 1 < self.source.len() && self.source[self.pos + 1].is_ascii_digit() {
                    is_float = true;
                    num_str.push(self.current());
                    self.advance();
                } else {
                    break; // dot not followed by digit, stop
                }
            } else {
                num_str.push(self.current());
                self.advance();
            }
        }

        let len = self.pos - start_pos;

        if is_float {
            match num_str.parse::<f64>() {
                Ok(value) => Ok(Token::new(
                    TokenKind::FloatLiteral(value),
                    Span::new(start_line, start_col, len),
                    num_str,
                )),
                Err(_) => Err(SSError::InvalidNumber {
                    value: num_str,
                    span: Span::new(start_line, start_col, len),
                }),
            }
        } else {
            match num_str.parse::<i64>() {
                Ok(value) => Ok(Token::new(
                    TokenKind::IntLiteral(value),
                    Span::new(start_line, start_col, len),
                    num_str,
                )),
                Err(_) => Err(SSError::InvalidNumber {
                    value: num_str,
                    span: Span::new(start_line, start_col, len),
                }),
            }
        }
    }

    fn read_identifier(&mut self) -> SSResult<Token> {
        let start_line = self.line;
        let start_col = self.column;
        let start_pos = self.pos;

        let mut ident = String::new();
        while !self.is_at_end() && (self.current().is_alphanumeric() || self.current() == '_') {
            ident.push(self.current());
            self.advance();
        }

        let len = self.pos - start_pos;
        let span = Span::new(start_line, start_col, len);

        let kind = match ident.as_str() {
            "let" => TokenKind::Let,
            "fn" => TokenKind::Fn,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "while" => TokenKind::While,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "true" => TokenKind::BoolLiteral(true),
            "false" => TokenKind::BoolLiteral(false),
            "int" => TokenKind::TypeInt,
            "float" => TokenKind::TypeFloat,
            "string" => TokenKind::TypeString,
            "bool" => TokenKind::TypeBool,
            "print" => TokenKind::Print,
            "len" => TokenKind::Len,
            "to_string" => TokenKind::ToString,
            _ => TokenKind::Identifier(ident.clone()),
        };

        Ok(Token::new(kind, span, ident))
    }

    fn skip_whitespace_and_comments(&mut self) {
        while !self.is_at_end() {
            match self.current() {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                '\n' => {
                    self.advance();
                    self.line += 1;
                    self.column = 1;
                }
                '/' if self.peek() == Some('/') => {
                    // Skip line comment
                    while !self.is_at_end() && self.current() != '\n' {
                        self.advance();
                    }
                }
                _ => break,
            }
        }
    }

    fn current(&self) -> char {
        self.source[self.pos]
    }

    fn peek(&self) -> Option<char> {
        if self.pos + 1 < self.source.len() {
            Some(self.source[self.pos + 1])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        if !self.is_at_end() {
            self.pos += 1;
            self.column += 1;
        }
    }

    fn match_char(&mut self, expected: char) -> bool {
        if !self.is_at_end() && self.current() == expected {
            self.advance();
            true
        } else {
            false
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.source.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_let() {
        let mut lexer = Lexer::new("let x = 42");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("x".to_string()));
        assert_eq!(tokens[2].kind, TokenKind::Equal);
        assert_eq!(tokens[3].kind, TokenKind::IntLiteral(42));
        assert_eq!(tokens[4].kind, TokenKind::EOF);
    }

    #[test]
    fn test_function_def() {
        let mut lexer = Lexer::new("fn add(a: int, b: int) -> int { return a + b }");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Fn);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("add".to_string()));
        assert_eq!(tokens[2].kind, TokenKind::LeftParen);
    }

    #[test]
    fn test_string_literal() {
        let mut lexer = Lexer::new("\"hello world\"");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::StringLiteral("hello world".to_string()));
    }

    #[test]
    fn test_operators() {
        let mut lexer = Lexer::new("== != >= <= > < + - * / %");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::EqualEqual);
        assert_eq!(tokens[1].kind, TokenKind::NotEqual);
        assert_eq!(tokens[2].kind, TokenKind::GreaterEq);
        assert_eq!(tokens[3].kind, TokenKind::LessEq);
        assert_eq!(tokens[4].kind, TokenKind::Greater);
        assert_eq!(tokens[5].kind, TokenKind::Less);
    }

    #[test]
    fn test_comments_skipped() {
        let mut lexer = Lexer::new("let x = 5 // this is a comment\nlet y = 10");
        let tokens = lexer.tokenize().unwrap();
        // Should have: let x = 5 let y = 10 EOF
        assert_eq!(tokens.len(), 9); // let x = 5 let y = 10 EOF
    }

    #[test]
    fn test_logical_keywords() {
        let mut lexer = Lexer::new("and or not true false");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::And);
        assert_eq!(tokens[1].kind, TokenKind::Or);
        assert_eq!(tokens[2].kind, TokenKind::Not);
        assert_eq!(tokens[3].kind, TokenKind::BoolLiteral(true));
        assert_eq!(tokens[4].kind, TokenKind::BoolLiteral(false));
    }
}
