pub fn hello() {
    println!("Hello from toy_compiler library!");
}

pub mod ast;
pub mod eval;
pub mod lexer;
pub mod parser;
pub mod token;
