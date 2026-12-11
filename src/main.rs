use std::collections::HashMap;

static KEYWORDS: &[(&str, Token)] = &[("let", Token::Let)];

#[derive(Debug, PartialEq, Clone)]
enum Token {
    Name(String),
    Value(i32),

    Let,

    Equals,
    Eof,
}

#[derive(Debug)]
enum Statement {
    Decleration { name: String, value: i32 },
}

struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
        }
    }

    fn current(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn next_token(&mut self) -> Token {
        loop {
            match self.current() {
                Some(c) => {
                    if c.is_whitespace() {
                        self.advance();
                    } else {
                        break;
                    }
                }
                None => break,
            }
        }

        match self.current() {
            None => Token::Eof,

            Some('=') => {
                self.advance();
                Token::Equals
            }

            Some(c) if c.is_ascii_digit() => {
                let mut number = String::new();

                loop {
                    match self.current() {
                        Some(c) => {
                            if c.is_ascii_digit() {
                                number.push(c);
                                self.advance();
                            } else {
                                break;
                            }
                        }
                        None => break,
                    }
                }

                Token::Value(number.parse().unwrap())
            }

            Some(c) if c.is_alphabetic() => {
                let mut name = String::new();

                loop {
                    match self.current() {
                        Some(c) => {
                            if c.is_alphanumeric() {
                                name.push(c);
                                self.advance();
                            } else {
                                break;
                            }
                        }
                        None => break,
                    }
                }

                match check_keyword(&name) {
                    Some(tok) => tok.clone(),
                    None => Token::Name(name),
                }
            }

            Some(c) => {
                panic!("unexpected char {}", c);
            }
        }
    }

    fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        loop {
            let token = self.next_token();

            if token == Token::Eof {
                tokens.push(Token::Eof);
                break;
            }

            tokens.push(token);
        }

        tokens
    }
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn current(&self) -> Token {
        self.tokens[self.position].clone()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn parse_statement(&mut self) -> Statement {
        match self.current() {
            Token::Let => self.parse_decleration(),
            other => panic!("expected statement found {:?}", other),
        }
    }

    fn parse_decleration(&mut self) -> Statement {
        self.advance();

        let name = match self.current() {
            Token::Name(name) => {
                self.advance();
                name
            }
            _ => panic!("expected name"),
        };

        match self.current() {
            Token::Equals => self.advance(),
            _ => panic!("expected '='"),
        }

        let value = match self.current() {
            Token::Value(v) => {
                self.advance();
                v
            }
            _ => panic!("expected value"),
        };

        Statement::Decleration { name, value }
    }

    fn parse_program(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();

        while self.current() != Token::Eof {
            statements.push(self.parse_statement());
        }

        statements
    }
}

struct Interpreter {
    statements: Vec<Statement>,
    variables: HashMap<String, i32>,
}

impl Interpreter {
    fn new(statements: Vec<Statement>) -> Self {
        Interpreter {
            statements,
            variables: HashMap::new(),
        }
    }
    fn run(&mut self) {
        for stmt in &self.statements {
            match stmt {
                Statement::Decleration { name, value } => {
                    self.variables.insert(name.clone(), *value);
                }
            }
        }
    }
}

fn main() {
    let mut lexer = Lexer::new("let hi = 5");
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let statements = parser.parse_program();
    let mut interpreter = Interpreter::new(statements);
    interpreter.run();
    println!("{:?}", interpreter.variables);
}

fn check_keyword(name: &str) -> Option<Token> {
    for kw in KEYWORDS {
        if kw.0 == name {
            return Some(kw.1.clone());
        }
    }
    None
}
