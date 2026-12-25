use std::env::args;
use toy_compiler::eval::eval;
use toy_compiler::lexer::Lexer;
use toy_compiler::parser::Parser;
use toy_compiler::token::{Token, TokenKind};

const USAGE: &str = "Usage: toy-compiler [--dump-tokens | --dump-ast] \"<expression>\"";

fn lex_all(source: &str) -> Vec<Token> {
    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();

    loop {
        match lexer.next_token() {
            Ok(token) => {
                let is_eof = token.kind == TokenKind::Eof;
                tokens.push(token);
                if is_eof {
                    break;
                }
            }
            Err(e) => {
                eprintln!("{}", e.render(source));
                std::process::exit(1);
            }
        }
    }

    tokens
}

fn eval_source(source: &str) {
    let tokens = lex_all(source);
    let mut parser = Parser::new(tokens);
    let ast = match parser.parse() {
        Ok(ast) => ast,
        Err(e) => {
            eprintln!("{}", e.render(source));
            std::process::exit(1);
        }
    };

    match eval(&ast) {
        Ok(value) => println!("{}", value),
        Err(e) => {
            eprintln!("error: {}", e.message);
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = args().collect();

    match args.len() {
        2 => {
            let source = &args[1];
            eval_source(source);
        }
        3 => {
            let flag = args[1].as_str();
            let source = &args[2];
            match flag {
                "--dump-tokens" => {
                    for token in lex_all(source) {
                        println!("{:?}", token);
                    }
                }
                "--dump-ast" => {
                    let tokens = lex_all(source);
                    let mut parser = Parser::new(tokens);
                    match parser.parse() {
                        Ok(ast) => println!("{:#?}", ast),
                        Err(e) => {
                            eprintln!("{}", e.render(source));
                            std::process::exit(1);
                        }
                    }
                }
                _ => {
                    eprintln!("{}", USAGE);
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("{}", USAGE);
            std::process::exit(1);
        }
    }
}
