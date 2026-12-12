use crate::{
    ast::{Expression, Statement},
    token::Token,
};
use std::{
    collections::HashMap,
    env,
    process::{Command, exit},
};

pub struct Interpreter {
    statements: Vec<Statement>,
    variables: HashMap<String, i32>,
}

impl Interpreter {
    pub fn new(statements: Vec<Statement>) -> Self {
        Interpreter {
            statements,
            variables: HashMap::new(),
        }
    }

    pub fn run(&mut self) {
        for stmt in &self.statements {
            match stmt {
                Statement::Decleration { name, value } => {
                    let v = self.eval(value);
                    self.variables.insert(name.clone(), v);
                }
                Statement::Cd { path } => {
                    if let Err(e) = env::set_current_dir(path) {
                        println!("{}", e);
                    }
                }
                Statement::Other { name } => match Command::new(name).spawn() {
                    Ok(mut child) => {
                        child.wait().unwrap();
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                    }
                },
                Statement::Exit => {
                    exit(0);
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
