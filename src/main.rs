enum Token {
    Name(String),
    Value(i32),
    Let,

    Equals,
    Eof,
}

struct Lexer {
    source: Vec<char>,
    position: usize,
}

fn main() {
    println!("Hello, world!");
}
