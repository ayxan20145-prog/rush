use crate::{
    ast::{Expression, Statement},
    token::{Token, Value},
};
use std::{
    collections::HashMap,
    env,
    process::{Command, exit},
};

struct Function {
    params: Vec<String>,
    body: Vec<Statement>,
}

pub struct Interpreter {
    statements: Vec<Statement>,
    variables: HashMap<String, Value>,
    functions: HashMap<String, Function>,
}

impl Interpreter {
    pub fn new(statements: Vec<Statement>) -> Self {
        Interpreter {
            statements,
            variables: HashMap::new(),
            functions: HashMap::new(),
        }
    }

    pub fn run(&mut self) {
        for stmt in self.statements.clone() {
            if self.run_stmt(&stmt).is_some() {
                break;
            }
        }
    }

    fn run_stmt(&mut self, stmt: &Statement) -> Option<Value> {
        match stmt {
            Statement::Decleration { name, value } => {
                let v = self.eval(value);
                self.variables.insert(name.clone(), v);
                None
            }
            Statement::Fn { name, params, body } => {
                self.functions.insert(
                    name.clone(),
                    Function {
                        params: params.clone(),
                        body: body.clone(),
                    },
                );
                None
            }
            Statement::Cd { path } => {
                if let Err(e) = env::set_current_dir(path) {
                    println!("{}", e);
                }
                None
            }
            Statement::If {
                condition,
                body,
                else_body,
            } => {
                let condition = self.eval(condition);

                let condition = match condition {
                    Value::Bool(b) => b,
                    _ => panic!("condition must be bool"),
                };

                if condition {
                    for stmt in body {
                        if let Some(v) = self.run_stmt(stmt) {
                            return Some(v);
                        }
                    }
                } else if let Some(eb) = else_body {
                    for stmt in eb {
                        if let Some(v) = self.run_stmt(stmt) {
                            return Some(v);
                        }
                    }
                }
                None
            }
            Statement::Return { value } => Some(match value {
                Some(v) => self.eval(v),
                None => Value::Null,
            }),
            Statement::Call { name, args } => {
                let (params, body) = match self.functions.get(name) {
                    Some(f) => (f.params.clone(), f.body.clone()),
                    None => panic!("undefined function: {}", name),
                };

                if params.len() != args.len() {
                    panic!(
                        "{} expects {} arguments got {}",
                        name,
                        params.len(),
                        args.len()
                    );
                }

                let arg_values: Vec<Value> = args.iter().map(|a| self.eval(a)).collect();

                let saved_vars = self.variables.clone();

                for i in 0..params.len() {
                    self.variables
                        .insert(params[i].clone(), arg_values[i].clone());
                }

                for stmt in &body {
                    if self.run_stmt(stmt).is_some() {
                        break;
                    }
                }

                self.variables = saved_vars;

                None
            }
            Statement::Other { name, args } => {
                let mut cmd = Command::new(name);
                for arg in args {
                    cmd.arg(self.eval(arg).to_string());
                }

                if let Err(e) = cmd.status() {
                    eprintln!("{}: {}", name, e);
                }
                None
            }
            Statement::Exit => {
                exit(0);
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
                        (Value::Int(a), Value::Int(b)) => Value::Int(a * b),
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
                    Token::Less => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Bool(a < b),
                        (Value::Int(a), Value::Float(b)) => Value::Bool(b > a as f64), // rust doesnt let int come first
                        (Value::Float(a), Value::Float(b)) => Value::Bool(a < b),
                        (Value::Float(a), Value::Int(b)) => Value::Bool(a < b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Bool(a < b),
                        _ => panic!("cant less"),
                    },
                    Token::LessEqual => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Bool(a <= b),
                        (Value::Int(a), Value::Float(b)) => Value::Bool(b >= a as f64), // rust doesnt let int come first
                        (Value::Float(a), Value::Float(b)) => Value::Bool(a <= b),
                        (Value::Float(a), Value::Int(b)) => Value::Bool(a <= b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Bool(a <= b),
                        _ => panic!("cant lessequal"),
                    },
                    Token::Greater => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Bool(a > b),
                        (Value::Int(a), Value::Float(b)) => Value::Bool(b < a as f64), // rust doesnt let int come first
                        (Value::Float(a), Value::Float(b)) => Value::Bool(a > b),
                        (Value::Float(a), Value::Int(b)) => Value::Bool(a > b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Bool(a > b),
                        _ => panic!("cant greater"),
                    },
                    Token::GreaterEqual => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Bool(a >= b),
                        (Value::Int(a), Value::Float(b)) => Value::Bool(b <= a as f64), // rust doesnt let int come first
                        (Value::Float(a), Value::Float(b)) => Value::Bool(a >= b),
                        (Value::Float(a), Value::Int(b)) => Value::Bool(a >= b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Bool(a >= b),
                        _ => panic!("cant greaterequal"),
                    },
                    Token::EqualEqual => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Bool(a == b),
                        (Value::Int(a), Value::Float(b)) => Value::Bool(b == a as f64), // rust doesnt let int come first
                        (Value::Float(a), Value::Float(b)) => Value::Bool(a == b),
                        (Value::Float(a), Value::Int(b)) => Value::Bool(a == b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Bool(a == b),
                        _ => panic!("cant greaterequal"),
                    },
                    Token::NotEqual => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Value::Bool(a != b),
                        (Value::Int(a), Value::Float(b)) => Value::Bool(b != a as f64), // rust doesnt let int come first
                        (Value::Float(a), Value::Float(b)) => Value::Bool(a != b),
                        (Value::Float(a), Value::Int(b)) => Value::Bool(a != b as f64),
                        (Value::Str(a), Value::Str(b)) => Value::Bool(a != b),
                        _ => panic!("cant greaterequal"),
                    },
                    _ => panic!("how"),
                }
            }
        }
    }
}
