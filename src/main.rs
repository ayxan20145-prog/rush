mod ast;
mod cli;
mod interpreter;
mod lexer;
mod parser;
mod token;

use clap::Parser as ClapParser;
use cli::Cli;
use interpreter::Interpreter;
use lexer::Lexer;
use parser::Parser;
use std::fs;

fn main() {
    let args = Cli::parse();
    let content = fs::read_to_string(&args.input).expect("Failed to read program");

    let mut lexer = Lexer::new(&content);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);
    let statements = parser.parse_program();

    let mut interpreter = Interpreter::new(statements);
    interpreter.run();
}
