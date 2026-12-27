use crate::ast::{BinOp, Expr};
use crate::lexer::CompileError;
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    pub fn advance(&mut self) -> &Token {
        let current_pos = self.pos;
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        &self.tokens[current_pos]
    }

    pub fn parse_primary(&mut self) -> Result<Expr, CompileError> {
        let token = self.peek();
        match token.kind {
            TokenKind::Int(n) => {
                self.advance();
                Ok(Expr::Int(n))
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expr()?; //thё? is the shorthand to raise an error else unfold ok val into expr
                let next = self.peek();
                if next.kind == TokenKind::RParen {
                    self.advance();
                    Ok(expr)
                } else {
                    Err(CompileError {
                        message: format!("expected ')', found {:?}", next.kind),
                        line: next.line,
                        col: next.col,
                    })
                }
            }
            _ => Err(CompileError {
                message: format!("expected an integer or '(', found {:?}", token.kind),
                line: token.line,
                col: token.col,
            }),
        }
    }

    pub fn parse(&mut self) -> Result<Expr, CompileError> {
        let expr = self.parse_expr()?;
        let token = self.peek();
        if token.kind == TokenKind::Eof {
            Ok(expr)
        } else {
            Err(CompileError {
                message: format!("unexpected trailing token: {:?}", token.kind),
                line: token.line,
                col: token.col,
            })
        }
    }

    pub fn parse_expr(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    pub fn parse_term(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_primary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.advance();
            let right = self.parse_primary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peek_and_advance_stay_at_eof() {
        let tokens = vec![
            Token::new(TokenKind::Int(1), 1, 1),
            Token::new(TokenKind::Plus, 1, 3),
            Token::new(TokenKind::Eof, 1, 4),
        ];
        let mut parser = Parser::new(tokens);

        assert_eq!(parser.peek().kind, TokenKind::Int(1));
        assert_eq!(parser.advance().kind, TokenKind::Int(1));
        assert_eq!(parser.peek().kind, TokenKind::Plus);
        assert_eq!(parser.advance().kind, TokenKind::Plus);
        assert_eq!(parser.advance().kind, TokenKind::Eof);
        // Calling advance() and peek() again must stay on Eof, not crash:
        assert_eq!(parser.advance().kind, TokenKind::Eof);
        assert_eq!(parser.peek().kind, TokenKind::Eof);
    }

    #[test]
    fn parses_int_and_parens() {
        // 42
        let mut p = Parser::new(vec![
            Token::new(TokenKind::Int(42), 1, 1),
            Token::new(TokenKind::Eof, 1, 3),
        ]);
        assert_eq!(p.parse_primary(), Ok(Expr::Int(42)));

        // ((42))
        let mut p = Parser::new(vec![
            Token::new(TokenKind::LParen, 1, 1),
            Token::new(TokenKind::LParen, 1, 2),
            Token::new(TokenKind::Int(42), 1, 3),
            Token::new(TokenKind::RParen, 1, 5),
            Token::new(TokenKind::RParen, 1, 6),
            Token::new(TokenKind::Eof, 1, 7),
        ]);
        assert_eq!(p.parse_primary(), Ok(Expr::Int(42)));

        // (42  (missing closing parenthesis)
        let mut p = Parser::new(vec![
            Token::new(TokenKind::LParen, 1, 1),
            Token::new(TokenKind::Int(42), 1, 2),
            Token::new(TokenKind::Eof, 1, 4),
        ]);
        assert!(p.parse_primary().is_err());
    }
    #[test]
    fn parses_precedence_and_associativity() {
        // 1 + 2 * 3  ->  1 + (2 * 3)
        let mut p = Parser::new(vec![
            Token::new(TokenKind::Int(1), 1, 1),
            Token::new(TokenKind::Plus, 1, 3),
            Token::new(TokenKind::Int(2), 1, 5),
            Token::new(TokenKind::Star, 1, 7),
            Token::new(TokenKind::Int(3), 1, 9),
            Token::new(TokenKind::Eof, 1, 10),
        ]);
        let expected = Expr::Binary {
            op: BinOp::Add,
            left: Box::new(Expr::Int(1)),
            right: Box::new(Expr::Binary {
                op: BinOp::Mul,
                left: Box::new(Expr::Int(2)),
                right: Box::new(Expr::Int(3)),
            }),
        };
        assert_eq!(p.parse_expr(), Ok(expected));

        // 8 - 3 - 2  ->  (8 - 3) - 2
        let mut p = Parser::new(vec![
            Token::new(TokenKind::Int(8), 1, 1),
            Token::new(TokenKind::Minus, 1, 3),
            Token::new(TokenKind::Int(3), 1, 5),
            Token::new(TokenKind::Minus, 1, 7),
            Token::new(TokenKind::Int(2), 1, 9),
            Token::new(TokenKind::Eof, 1, 10),
        ]);
        let expected = Expr::Binary {
            op: BinOp::Sub,
            left: Box::new(Expr::Binary {
                op: BinOp::Sub,
                left: Box::new(Expr::Int(8)),
                right: Box::new(Expr::Int(3)),
            }),
            right: Box::new(Expr::Int(2)),
        };
        assert_eq!(p.parse_expr(), Ok(expected));
    }

    fn parse_source(input: &str) -> Result<Expr, CompileError> {
        let mut lexer = crate::lexer::Lexer::new(input);
        let mut tokens = Vec::new();
        loop {
            let tok = lexer.next_token()?;
            let is_eof = tok.kind == TokenKind::Eof;
            tokens.push(tok);
            if is_eof {
                break;
            }
        }
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn reports_parse_errors_with_positions() {
        // 1. Missing operand after '+' -> points at Eof (col 4)
        let err = parse_source("1 +").unwrap_err();
        assert_eq!((err.line, err.col), (1, 4));
        assert!(err.message.contains("expected an integer or '('"));

        // 2. Missing closing ')' -> points at Eof (col 7)
        let err = parse_source("(1 + 2").unwrap_err();
        assert_eq!((err.line, err.col), (1, 7));
        assert!(err.message.contains("expected ')'"));

        // 3. Leftover token ')' -> points at ')' (col 7)
        let err = parse_source("1 + 2 )").unwrap_err();
        assert_eq!((err.line, err.col), (1, 7));
        assert!(err.message.contains("unexpected trailing token"));

        // 4. Two numbers with no operator -> points at '2' (col 3)
        let err = parse_source("1 2").unwrap_err();
        assert_eq!((err.line, err.col), (1, 3));
        assert!(err.message.contains("unexpected trailing token"));
    }
}
