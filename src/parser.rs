use crate::token::{Token, TokenKind};
use crate::ast::Expr;
use crate::lexer::CompileError;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {tokens, pos:0}
    }

    pub fn peek(&self) -> &Token{
        &self.tokens[self.pos]
    }

    pub fn advance(&mut self) -> &Token{
        let current_pos = self.pos;
        if self.pos + 1 < self.tokens.len(){
            self.pos +=1;
        }
        &self.tokens[current_pos]
    }

    pub fn parse_primary(&mut self) -> Result<Expr, CompileError> {
        let token = self.peek();
        match token.kind{
            TokenKind::Int(n) => {
                self.advance();
                Ok(Expr::Int(n))
            }
            TokenKind::LParen=>{
                self.advance();
                let expr= self.parse_expr()?; //thё? is the shorthand to raise an error else unfold ok val into expr
                let next = self.peek();
                if next.kind == TokenKind::RParen{
                    self.advance();
                    Ok(expr)
                } else {
                    Err(CompileError { message: format!("expected ')', found {:?}",next.kind),
                    line: next.line, 
                    col: next.col,
                })
                }
            }
            _ => Err(CompileError{
                message: format!("expected an integer, found {:?}", token.kind), 
                line: token.line,
                col: token.col,
            }),

    }

}

    pub fn parse_expr(&mut self) -> Result<Expr, CompileError> {
        self.parse_primary()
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
}