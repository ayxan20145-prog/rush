use crate::token::{Token, Value};

#[derive(Debug, Clone)]
pub enum Statement {
    Decleration {
        name: String,
        value: Expression,
    },
    Cd {
        path: String,
    },
    If {
        condition: Expression,
        body: Vec<Statement>,
        else_body: Option<Vec<Statement>>,
    },
    Other {
        name: String,
        args: Vec<Expression>,
    },
    Exit,
}

#[derive(Debug, Clone)]
pub enum Expression {
    Value(Value),
    Operation(Box<Expression>, Token, Box<Expression>),
    Variable(String),
}
