pub fn hello(){
    println!("Hello from toy_compiler library!");
}

pub mod token;
pub mod lexer;
pub mod ast;
pub mod parser;
pub mod eval;
