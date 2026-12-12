pub static KEYWORDS: &[(&str, Token)] = &[
    ("let", Token::Let),
    ("cd", Token::Cd),
    ("exit", Token::Exit),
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
    Value(i32),

    Let,
    Cd,
    Exit,

    Plus,
    Minus,
    Star,
    Slash,
    Equals,
    Newline,
    Eof,
}
