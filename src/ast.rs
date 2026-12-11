use crate::token::Token;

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
