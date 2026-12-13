use std::fmt;

pub static KEYWORDS: &[(&str, Token)] = &[
    ("let", Token::Let),
    ("cd", Token::Cd),
    ("exit", Token::Exit),
    ("if", Token::If),
    ("else", Token::Else),
    ("endif", Token::Endif),
];

pub fn check_keyword(name: &str) -> Option<Token> {
    for kw in KEYWORDS {
        if kw.0 == name {
            return Some(kw.1.clone());
        }
    }
    None
}

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Name(String),
    DollarName(String),
    Value(Value),

    Let,
    Cd,
    If,
    Else,
    Endif,
    Exit,

    Plus,
    Minus,
    Star,
    Slash,
    Equals,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    EqualEqual,
    NotEqual,
    Newline,
    Eof,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i32),
    Float(f64),
    Str(String),
    Bool(bool),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(v) => write!(f, "{}", v),
            Value::Float(v) => write!(f, "{}", v),
            Value::Str(v) => write!(f, "{}", v),
            Value::Bool(v) => write!(f, "{}", v),
        }
    }
}
