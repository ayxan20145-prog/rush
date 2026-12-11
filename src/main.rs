mod ast;
mod interpreter;
mod lexer;
mod parser;
mod token;

use interpreter::Interpreter;
use lexer::Lexer;
use parser::Parser;

fn main() {
    let mut lexer = Lexer::new("let hi = 5 + 2");
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let statements = parser.parse_program();
    let mut interpreter = Interpreter::new(statements);
    interpreter.run();
}
