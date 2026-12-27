use crate::ast::{BinOp, Expr};
use crate::lexer::CompileError;

pub fn eval(expr: &Expr) -> Result<i64, CompileError> {
    match expr {
        Expr::Int(n) => Ok(*n),
        Expr::Binary { op, left, right } => {
            let l = eval(left)?;
            let r = eval(right)?;

            match op {
                BinOp::Add => l
                    .checked_add(r)
                    .ok_or_else(|| runtime_error("integer overflow in addition")),
                BinOp::Sub => l
                    .checked_sub(r)
                    .ok_or_else(|| runtime_error("integer overflow in subtraction")),
                BinOp::Mul => l
                    .checked_mul(r)
                    .ok_or_else(|| runtime_error("integer overflow in multiplication")),
                BinOp::Div => {
                    if r == 0 {
                        return Err(runtime_error("division by zero"));
                    }
                    l.checked_div(r)
                        .ok_or_else(|| runtime_error("integer overflow in division"))
                }
            }
        }
    }
}

fn runtime_error(message: &str) -> CompileError {
    CompileError {
        message: message.to_string(),
        line: 1,
        col: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use crate::token::TokenKind;

    fn run(input: &str) -> Result<i64, CompileError> {
        let mut lexer = Lexer::new(input);
        let mut tokens = Vec::new();
        loop {
            let tok = lexer.next_token()?;
            let is_eof = tok.kind == TokenKind::Eof;
            tokens.push(tok);
            if is_eof {
                break;
            }
        }
        let ast = Parser::new(tokens).parse()?;
        eval(&ast)
    }

    #[test]
    fn evaluates_arithmetic_expressions() {
        assert_eq!(run("42"), Ok(42));
        assert_eq!(run("1 + 2 * 3"), Ok(7));
        assert_eq!(run("(1 + 2) * 3"), Ok(9));
        assert_eq!(run("8 - 3 - 2"), Ok(3));
        assert_eq!(run("20 / 10 / 2"), Ok(1));
        assert_eq!(run("12 + 3 * (4 - 1)"), Ok(21));
    }

    #[test]
    fn catches_division_by_zero_and_overflow() {
        let div_zero = run("4 / 0").unwrap_err();
        assert!(div_zero.message.contains("division by zero"));

        let overflow = run("9223372036854775807 + 1").unwrap_err();
        assert!(overflow.message.contains("overflow"));
    }
}
