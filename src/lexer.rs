use crate::token::{Token, Value, check_keyword};

pub struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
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
                Some(c) if c.is_whitespace() && c != '\n' => {
                    self.advance();
                }
                _ => break,
            }
        }

        match self.current() {
            None => Token::Eof,

            Some('\n') => {
                self.advance();
                Token::Newline
            }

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

                match self.current() {
                    Some('=') => {
                        self.advance();
                        Token::EqualEqual
                    }
                    _ => Token::Equals,
                }
            }

            Some('<') => {
                self.advance();

                match self.current() {
                    Some('=') => {
                        self.advance();
                        Token::LessEqual
                    }
                    _ => Token::Less,
                }
            }

            Some('>') => {
                self.advance();

                match self.current() {
                    Some('=') => {
                        self.advance();
                        Token::GreaterEqual
                    }
                    _ => Token::Greater,
                }
            }

            Some('!') => {
                self.advance();

                match self.current() {
                    Some('=') => {
                        self.advance();
                        Token::NotEqual
                    }
                    _ => panic!("expected '=' after '!'"),
                }
            }

            Some('(') => {
                self.advance();
                Token::LParen
            }

            Some(')') => {
                self.advance();
                Token::RParen
            }

            Some(',') => {
                self.advance();
                Token::Comma
            }

            Some('"') => {
                self.advance();
                let mut variable = String::new();
                loop {
                    match self.current() {
                        None => panic!("unterminated string"),
                        Some('"') => {
                            self.advance();
                            break;
                        }
                        Some('\\') => {
                            self.advance();
                            let esc = self.current().expect("unterminated escape in string");
                            self.advance();
                            variable.push(match esc {
                                'n' => '\n',
                                't' => '\t',
                                'r' => '\r',
                                '0' => '\0',
                                other => panic!("unknown escape: \\{}", other),
                            });
                        }
                        Some(c) => {
                            self.advance();
                            variable.push(c);
                        }
                    }
                }
                Token::Value(Value::Str(variable))
            }

            Some(c) if c.is_ascii_digit() => {
                let mut number = String::new();
                let mut is_float = false;

                loop {
                    match self.current() {
                        Some(c) if c.is_ascii_digit() => {
                            number.push(c);
                            self.advance();
                        }

                        Some('.') if !is_float => {
                            is_float = true;
                            number.push('.');
                            self.advance();
                        }

                        _ => break,
                    }
                }

                if is_float {
                    Token::Value(Value::Float(number.parse().unwrap()))
                } else {
                    Token::Value(Value::Int(number.parse().unwrap()))
                }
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

                if name == "true" || name == "false" {
                    return Token::Value(Value::Bool(name.parse().unwrap()));
                }

                match check_keyword(&name) {
                    Some(tok) => tok.clone(),
                    None => Token::Name(name),
                }
            }

            Some('$') => {
                self.advance();
                let mut name = String::new();
                loop {
                    match self.current() {
                        Some(c) if c.is_alphanumeric() || c == '_' => {
                            name.push(c);
                            self.advance();
                        }
                        _ => break,
                    }
                }
                if name.is_empty() {
                    panic!("expected variable name after '$'");
                }
                Token::DollarName(name)
            }

            Some(c) => {
                panic!("unexpected char {}", c);
            }
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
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
