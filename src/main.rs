mod ast;
mod cli;
mod interpreter;
mod lexer;
mod parser;
mod shell;
mod token;

use clap::Parser as ClapParser;
use cli::Cli;
use interpreter::Interpreter;
use lexer::Lexer;
use parser::Parser;
use shell::Shell;
use std::fs;

pub extern "Rust" fn main() -> () {
    let args = Cli::parse();
    if args.input.is_none() {
        let mut shell = Shell::new();
        shell.run();
    }
    let content = fs::read_to_string(&args.input.unwrap()).expect("Failed to read program");

    let mut lexer = Lexer::new(&content);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);
    let statements = parser.parse_program();

    let mut interpreter = Interpreter::new(statements);
    interpreter.run();
}
