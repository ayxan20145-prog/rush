use std::collections::HashMap;

static KEYWORDS: &[(&str, Token)] = &[("let", Token::Let)];

#[derive(Debug, PartialEq, Clone)]
enum Token {
    Name(String),
    Value(i32),

    Let,

    Plus,
    Minus,
    Star,
    Slash,
    Equals,
    Eof,
}

#[derive(Debug)]
enum Statement {
    Decleration { name: String, value: Expression },
}

#[derive(Debug)]
enum Expression {
    Value(i32),
    Operation(Box<Expression>, Token, Box<Expression>),
    Variable(String),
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

            Some('+') => {
                self.advance();
                Token::Plus
            }

            Some('-') => {
                self.advance();
                Token::Minus
            }

            Some('*') => {
                self.advance();
                Token::Star
            }

            Some('/') => {
                self.advance();
                Token::Slash
            }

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

        let value = self.parse_expression();

        Statement::Decleration { name, value }
    }

    fn parse_expression(&mut self) -> Expression {
        let mut left = match self.current() {
            Token::Value(v) => {
                self.advance();
                Expression::Value(v)
            }
            Token::Name(n) => {
                self.advance();
                Expression::Variable(n)
            }
            _ => panic!("expected value"),
        };

        loop {
            let op = match self.current() {
                Token::Plus | Token::Minus | Token::Star | Token::Slash => {
                    let op = self.current();
                    self.advance();
                    op
                }

                _ => break,
            };

            let right = match self.current() {
                Token::Value(v) => {
                    self.advance();
                    Expression::Value(v)
                }
                Token::Name(n) => {
                    self.advance();
                    Expression::Variable(n)
                }
                _ => panic!("expected value"),
            };

            left = Expression::Operation(Box::new(left), op, Box::new(right));
        }

        left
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
                    let v = self.eval(value);
                    self.variables.insert(name.clone(), v);
                }
            }
        }
    }

    fn eval(&self, expr: &Expression) -> i32 {
        match expr {
            Expression::Value(v) => *v,
            Expression::Variable(n) => *self
                .variables
                .get(n)
                .unwrap_or_else(|| panic!("undefined variable: {}", n)),
            Expression::Operation(left, op, right) => {
                let l = self.eval(left);
                let r = self.eval(right);
                match op {
                    Token::Plus => l + r,
                    Token::Minus => l - r,
                    Token::Star => l * r,
                    Token::Slash => l / r,
                    _ => panic!("how"),
                }
            }
        }
    }
}

fn main() {
    let mut lexer = Lexer::new("let hi = 5 + 2");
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
