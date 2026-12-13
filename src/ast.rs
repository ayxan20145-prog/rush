use crate::token::{Token, Value};

#[derive(Debug)]
pub enum Statement {
    Decleration { name: String, value: Expression },
    Cd { path: String },
    Other { name: String, args: Vec<Expression> },
    Exit,
}

#[derive(Debug)]
pub enum Expression {
    Value(Value),
    Operation(Box<Expression>, Token, Box<Expression>),
    Variable(String),
}
