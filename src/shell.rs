use crate::{interpreter::Interpreter, lexer::Lexer, parser::Parser};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub struct Shell {
    running: bool,
    cwd: PathBuf,
    user: String,
    host: String,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            running: true,
            cwd: env::current_dir().unwrap(),
            user: env::var("USER").unwrap_or("unknown".to_string()),
            host: fs::read_to_string("/etc/hostname")
                .unwrap()
                .trim()
                .to_string(),
        }
    }

    pub fn run(&mut self) {
        while self.running {
            self.cwd = env::current_dir().unwrap();
            self.prompt();

            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();

            let mut lexer = Lexer::new(&input);
            let tokens = lexer.tokenize();
            let mut parser = Parser::new(tokens);
            let statements = parser.parse_program();
            let mut interpreter = Interpreter::new(statements);
            interpreter.run();
        }
    }

    fn prompt(&self) {
        print!(
            "[{}@{}:{}]$ ",
            self.user,
            self.host,
            shorten_path(&self.cwd)
        );
        io::stdout().flush().unwrap();
    }
}

fn shorten_path(path: &Path) -> String {
    let home = env::var("HOME").unwrap();
    let path = path.to_string_lossy();
    path.replace(&home, "~")
}
