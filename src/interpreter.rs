use crate::{
    ast::{Expression, Statement},
    token::{Token, Value},
};
use std::{
    collections::HashMap,
    env,
    process::{Command, exit},
};

pub struct Interpreter {
    statements: Vec<Statement>,
    variables: HashMap<String, Value>,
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
                Statement::Other { name, args } => {
                    let mut cmd = Command::new(name);
                    for arg in args {
                        let s = match arg {
                            Expression::Variable(v) => v.clone(),
                            other => self.eval(other).to_string(),
                        };
                        cmd.arg(s);
                    }

                    if let Err(e) = cmd.status() {
                        eprintln!("{}: {}", name, e);
                    }
                }
                Statement::Exit => {
                    exit(0);
                }
            }
        }
    }

    fn eval(&self, expr: &Expression) -> Value {
        match expr {
            Expression::Value(v) => v.clone(),
            Expression::Variable(n) => self
                .variables
                .get(n)
                .unwrap_or_else(|| panic!("undefined variable: {}", n))
                .clone(),
            Expression::Operation(left, op, right) => {
                let l = self.eval(left);
                let r = self.eval(right);
                match op {
                    Token::Plus => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Int(a + b),
                        (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 + b),
                        (Value::Float(a), Value::Float(b)) => Value::Float(a + b),
                        (Value::Float(a), Value::Int(b)) => Value::Float(a + b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Str(a + &b),
                        _ => panic!("cant add"),
                    },
                    Token::Minus => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Int(a - b),
                        (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 - b),
                        (Value::Float(a), Value::Float(b)) => Value::Float(a - b),
                        (Value::Float(a), Value::Int(b)) => Value::Float(a - b as f64),
                        _ => panic!("cant sub"),
                    },
                    Token::Star => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Int(a + b),
                        (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 * b),
                        (Value::Float(a), Value::Float(b)) => Value::Float(a * b),
                        (Value::Float(a), Value::Int(b)) => Value::Float(a * b as f64),
                        _ => panic!("cant mul"),
                    },
                    Token::Slash => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Int(a / b),
                        (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 / b),
                        (Value::Float(a), Value::Float(b)) => Value::Float(a / b),
                        (Value::Float(a), Value::Int(b)) => Value::Float(a / b as f64),
                        _ => panic!("cant div"),
                    },
                    _ => panic!("how"),
                }
            }
        }
    }
}
