use crate::{
    ast::{Expression, Statement},
    token::{Token, Value},
};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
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
            Token::Cd => self.parse_cd(),
            Token::If => self.parse_if(),
            Token::Fn => self.parse_fn(),
            Token::Return => self.parse_return(),
            Token::Call => self.parse_call(),
            Token::Exit => self.parse_exit(),
            _ => self.parse_other(),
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

    fn parse_cd(&mut self) -> Statement {
        self.advance();

        let path = match self.current() {
            Token::Name(name) => {
                self.advance();
                name
            }
            _ => panic!("expected path"),
        };

        Statement::Cd { path }
    }

    fn parse_if(&mut self) -> Statement {
        self.advance();

        let condition = self.parse_expression();

        match self.current() {
            Token::Newline => self.advance(),
            _ => panic!("expected newline"),
        }

        let mut body = Vec::new();

        loop {
            match self.current() {
                Token::Newline => self.advance(),
                Token::Else | Token::Endif => break,
                Token::Eof => panic!("eof in if body"),
                _ => body.push(self.parse_statement()),
            }
        }

        let else_body = if self.current() == Token::Else {
            self.advance();

            match self.current() {
                Token::Newline => self.advance(),
                _ => panic!("expected newline"),
            }
            let mut body = Vec::new();

            loop {
                match self.current() {
                    Token::Newline => self.advance(),
                    Token::Else | Token::Endif => break,
                    Token::Eof => panic!("eof in else body"),
                    _ => body.push(self.parse_statement()),
                }
            }

            self.advance();

            Some(body)
        } else {
            None
        };

        self.advance();

        Statement::If {
            condition,
            body,
            else_body,
        }
    }

    fn parse_other(&mut self) -> Statement {
        let name = match self.current() {
            Token::Name(name) => {
                self.advance();
                name
            }
            _ => panic!("expected name"),
        };

        let mut args = Vec::new();
        loop {
            match self.current() {
                Token::Newline | Token::Eof => break,
                Token::Name(n) => {
                    self.advance();
                    args.push(Expression::Value(Value::Str(n)));
                }
                Token::DollarName(n) => {
                    self.advance();
                    args.push(Expression::Variable(n));
                }
                _ => args.push(self.parse_expression()),
            }
        }

        Statement::Other { name, args }
    }

    fn parse_fn(&mut self) -> Statement {
        self.advance();

        let name = match self.current() {
            Token::Name(name) => {
                self.advance();
                name
            }
            _ => panic!("expected name"),
        };

        match self.current() {
            Token::LParen => self.advance(),
            _ => panic!("expected '('"),
        }

        let mut params = Vec::new();

        while self.current() != Token::RParen {
            let name = match self.current() {
                Token::Name(name) => {
                    self.advance();
                    name
                }
                _ => panic!("expected name"),
            };
            params.push(name);
            if self.current() == Token::Comma {
                self.advance();
            }
        }
        self.advance();

        match self.current() {
            Token::Newline => self.advance(),
            _ => panic!("expected newline"),
        }

        let mut body = Vec::new();
        loop {
            match self.current() {
                Token::Newline => self.advance(),
                Token::Endfn => break,
                Token::Eof => panic!("eof in fn body"),
                _ => body.push(self.parse_statement()),
            }
        }
        self.advance();

        Statement::Fn { name, params, body }
    }

    fn parse_return(&mut self) -> Statement {
        self.advance();
        match self.current() {
            Token::Newline | Token::Eof => Statement::Return { value: None },
            _ => Statement::Return {
                value: Some(self.parse_expression()),
            },
        }
    }

    fn parse_call(&mut self) -> Statement {
        self.advance();

        let name = match self.current() {
            Token::Name(name) => {
                self.advance();
                name
            }
            _ => panic!("expected name"),
        };

        match self.current() {
            Token::LParen => self.advance(),
            _ => panic!("expected '('"),
        }

        let mut args = Vec::new();
        while self.current() != Token::RParen {
            args.push(self.parse_expression());
            if self.current() == Token::Comma {
                self.advance();
            }
        }

        self.advance();

        Statement::Call { name, args }
    }

    fn parse_exit(&mut self) -> Statement {
        self.advance();

        Statement::Exit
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
            Token::DollarName(n) => {
                self.advance();
                Expression::Variable(n)
            }
            _ => panic!("expected value"),
        };

        loop {
            let op = match self.current() {
                Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Slash
                | Token::Less
                | Token::LessEqual
                | Token::Greater
                | Token::GreaterEqual
                | Token::EqualEqual
                | Token::NotEqual => {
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

    pub fn parse_program(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();

        loop {
            match self.current() {
                Token::Eof => break,
                Token::Newline => {
                    self.advance();
                    continue;
                }
                _ => statements.push(self.parse_statement()),
            }
        }

        statements
    }
}
